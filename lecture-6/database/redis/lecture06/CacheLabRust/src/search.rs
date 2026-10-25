use std::time::Duration;
use std::{
    fmt::Display,
    sync::{
        Arc,
        atomic::{
            AtomicUsize,
            Ordering,
        },
    },
};

use anyhow::bail;
use chrono::{
    DateTime,
    Utc,
};
use mongodb::options::UpdateOptions;
use mongodb::{
    Client,
    Collection,
    bson::{
        Bson,
        DateTime as BsonDateTime,
        Document,
        doc,
    },
    options::ClientOptions,
};
use redis::Commands as _;
use rust_decimal::Decimal;
use serde::{
    Deserialize,
    Serialize,
};

#[derive(Debug, Clone)]
pub struct SearchRequest {
    pub city: String,
    pub origin: String,
    pub destination: String,
    pub start_time: chrono::DateTime<Utc>,
    pub end_time: chrono::DateTime<Utc>,
}

// Task 2 "Build a complete key"
impl Display for SearchRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let SearchRequest {
            city,
            origin,
            destination,
            start_time,
            end_time,
        } = self;

        f.write_fmt(format_args!(
            "{city}:{origin}:{destination}:{start_time}:{end_time}"
        ))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Journey {
    pub city_id: String,
    pub route_id: String,
    pub from_stop_id: String,
    pub to_stop_id: String,
    pub trip_id: String,
    pub departure_utc: DateTime<Utc>,
    pub arrival_utc: DateTime<Utc>,
    pub available_seats: i32,
    pub price: Decimal,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedValue {
    pub schema_version: String,
    pub cached_at: chrono::DateTime<Utc>,
    pub journeys: Vec<Journey>,
}

pub struct MongoJourneySearch {
    collection: Collection<Document>,
    calls: Arc<AtomicUsize>,
    delay_milliseconds: u64,
}

pub struct CachedJourneySearch<'a> {
    mongo: &'a mut MongoJourneySearch,
    redis: &'a mut redis::Connection,
    expiry_seconds: u64,
}

impl<'a> CachedJourneySearch<'a> {
    pub fn new(
        mongo: &'a mut MongoJourneySearch,
        redis: &'a mut redis::Connection,
    ) -> Self {
        Self {
            mongo,
            redis,
            expiry_seconds: 20,
        }
    }

    pub fn new_ex(
        mongo: &'a mut MongoJourneySearch,
        redis: &'a mut redis::Connection,
        expiry_seconds: u64,
    ) -> Self {
        Self {
            mongo,
            redis,
            expiry_seconds,
        }
    }

    pub async fn fetch(
        &mut self,
        q: &SearchRequest,
    ) -> anyhow::Result<CachedValue> {
        let key = q.to_string();

        if let Ok(value) = self.redis.get::<_, String>(&key) {
            println!("hit");
            return serde_json::from_str::<CachedValue>(&value)
                .map_err(|e| anyhow::anyhow!(e));
        }

        println!("miss");
        let journeys = self.mongo.fetch(q).await?;
        let calls = self.mongo.calls();

        let cached_value = CachedValue {
            schema_version: "v2".to_owned(),
            cached_at: Utc::now(),
            journeys,
        };

        println!("mongo calls: {calls}");

        let value = serde_json::to_string(&cached_value)?;
        let () = self.redis.set_ex(key, value, self.expiry_seconds)?;

        Ok(cached_value)
    }
}

impl MongoJourneySearch {
    pub async fn new() -> mongodb::error::Result<Self> {
        let mut settings =
            ClientOptions::parse("mongodb://127.0.0.1:27017").await?;

        settings.server_selection_timeout = Some(Duration::from_secs(2));
        settings.connect_timeout = Some(Duration::from_secs(1));

        let client = Client::with_options(settings)?;
        let collection = client
            .database("mobility")
            .collection::<Document>("journey_search");

        Ok(Self {
            collection,
            calls: Arc::new(AtomicUsize::new(0)),
            delay_milliseconds: 0,
        })
    }

    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::Relaxed)
    }

    pub fn set_delay_milliseconds(&mut self, milliseconds: u64) {
        self.delay_milliseconds = milliseconds;
    }

    pub async fn fetch(
        &self,
        q: &SearchRequest,
    ) -> anyhow::Result<Vec<Journey>> {
        if self.delay_milliseconds > 0 {
            tokio::time::sleep(Duration::from_millis(self.delay_milliseconds))
                .await;
        }

        self.calls.fetch_add(1, Ordering::Relaxed);

        let range = doc! {
            "$gte": BsonDateTime::from_millis(q.start_time.timestamp_millis()),
            "$lt": BsonDateTime::from_millis(q.end_time.timestamp_millis()),
        };

        let pipeline = vec![
            doc! {
                "$match": {
                    "_id": {
                        "$regex": "^LAB05:"
                    },
                    "cityId": &q.city,
                    "fromStopId": &q.origin,
                    "toStopId": &q.destination,
                }
            },
            doc! {
                "$unwind": "$departures"
            },
            doc! {
                "$match": {
                    "departures.status": "Scheduled",
                    "departures.departureUtc": range,
                }
            },
            doc! {
                "$sort": {
                    "departures.departureUtc": 1
                }
            },
        ];

        let mut cursor = self.collection.aggregate(pipeline).await?;
        let mut journeys = Vec::new();

        while cursor.advance().await? {
            let document = cursor.deserialize_current()?;
            let journey = Self::parse_journey(&document)?;
            journeys.push(journey);
        }

        Ok(journeys)
    }

    fn parse_journey(document: &Document) -> anyhow::Result<Journey> {
        let trip = document.get_document("departures")?;

        let city_id = document.get_str("cityId")?.to_owned();
        let route_id = document.get_str("routeId")?.to_owned();
        let from_stop_id = document.get_str("fromStopId")?.to_owned();
        let to_stop_id = document.get_str("toStopId")?.to_owned();

        let trip_id = trip.get_str("tripId")?.to_owned();

        let departure_utc = trip.get_datetime("departureUtc")?.to_system_time();

        let arrival_utc = trip.get_datetime("arrivalUtc")?.to_system_time();

        let departure_utc: DateTime<Utc> = departure_utc.into();
        let arrival_utc: DateTime<Utc> = arrival_utc.into();

        let available_seats = trip.get_i32("availableSeats")?;

        let price = match document.get("price") {
            Some(Bson::Decimal128(value)) => value
                .to_string()
                .parse::<Decimal>()
                .map_err(|e| mongodb::error::Error::custom(e.to_string()))?,
            Some(Bson::Int32(value)) => Decimal::from(*value),
            Some(Bson::Int64(value)) => Decimal::from(*value),
            Some(Bson::Double(value)) => {
                Decimal::from_str_exact(&value.to_string())
                    .map_err(|e| mongodb::error::Error::custom(e.to_string()))?
            }
            Some(Bson::String(value)) => value
                .parse::<Decimal>()
                .map_err(|e| mongodb::error::Error::custom(e.to_string()))?,
            _ => {
                bail!("Missing or unsupported price value",);
            }
        };

        let currency = document.get_str("currency")?.to_owned();

        Ok(Journey {
            city_id,
            route_id,
            from_stop_id,
            to_stop_id,
            trip_id,
            departure_utc,
            arrival_utc,
            available_seats,
            price,
            currency,
        })
    }

    pub async fn cancel_trips(&self) -> anyhow::Result<()> {
        let filter = doc! {
            "_id": {
                "$regex": "^LAB05:"
            },
            "departures.tripId": "LAB05-T-OK",
        };

        let update = doc! {
            "$set": {
                "departures.$[trip].status": "Cancelled",
            }
        };

        let options = UpdateOptions::builder()
            .array_filters(vec![doc! {
                "trip.tripId": "LAB05-T-OK",
            }])
            .build();

        self.collection
            .update_many(filter, update)
            .with_options(options)
            .await?;

        Ok(())
    }
}
