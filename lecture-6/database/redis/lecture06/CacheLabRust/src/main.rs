use chrono::Utc;
use redis::{
    Commands,
    Connection,
};

use crate::search::{
    CachedJourneySearch,
    MongoJourneySearch,
    SearchRequest,
};

mod search;

fn task_2(con: &mut Connection) -> anyhow::Result<()> {
    let cached_value = "[
  {
    _id: 'LAB05:A',
    cityId: 'CPH',
    routeId: 'LINE-M2',
    fromStopId: 'STOP-NORREPORT',
    toStopId: 'STOP-AIRPORT',
    serviceDate: '2026-10-02',
    schemaVersion: 1,
    price: Decimal128('36.00'),
    currency: 'DKK',
    departure: {
      tripId: 'LAB05-T-OK',
      departureUtc: ISODate('2026-10-02T06:20:00.000Z'),
      arrivalUtc: ISODate('2026-10-02T06:40:00.000Z'),
      availableSeats: 10,
      status: 'Scheduled'
    }
  }
]";

    // 2.1
    let _: redis::RedisResult<()> = con.set_ex(
        "search:LAB06:CPH:STOP-NORREPORT:STOP-AIRPORT",
        cached_value,
        5 * 60,
    );

    // 2.2 - query 18:00-19:00 UTC
    // returns []

    // 2.3
    let val: Option<String> =
        con.get("search:LAB06:CPH:STOP-NORREPORT:STOP-AIRPORT").ok();

    // 2.4
    // Key             = search:LAB06:CPH:STOP-NORREPORT:STOP-AIRPORT
    // Cached result   = value of cached_value
    // Task 2.2 result = []
    assert_eq!(val, Some(cached_value.to_owned()));

    task_2_check_keys()
}

fn parse_date(s: &str) -> anyhow::Result<chrono::DateTime<Utc>> {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|d| d.to_utc())
        .map_err(|e| anyhow::anyhow!(e))
}

fn task_2_check_keys() -> anyhow::Result<()> {
    // Test case: Morning and evening searches
    {
        assert_ne!(
            SearchRequest {
                city: "CPH".to_owned(),
                origin: "STOP-NORREPORT".to_owned(),
                destination: "STOP-AIRPORT".to_owned(),
                start_time: parse_date("2026-10-02T06:00:00Z")?,
                end_time: parse_date("2026-10-02T07:00:00Z")?,
            }
            .to_string(),
            SearchRequest {
                city: "CPH".to_owned(),
                origin: "STOP-NORREPORT".to_owned(),
                destination: "STOP-AIRPORT".to_owned(),
                start_time: parse_date("2026-10-02T18:00:00Z")?,
                end_time: parse_date("2026-10-02T19:00:00Z")?,
            }
            .to_string(),
        );
    }

    // Test case: Origin and destination reversed
    {
        assert_ne!(
            SearchRequest {
                city: "CPH".to_owned(),
                origin: "STOP-NORREPORT".to_owned(),
                destination: "STOP-AIRPORT".to_owned(),
                start_time: parse_date("2026-10-02T06:00:00Z")?,
                end_time: parse_date("2026-10-02T07:00:00Z")?,
            }
            .to_string(),
            SearchRequest {
                city: "CPH".to_owned(),
                origin: "STOP-AIRPORT".to_owned(),
                destination: "STOP-NORREPORT".to_owned(),
                start_time: parse_date("2026-10-02T06:00:00Z")?,
                end_time: parse_date("2026-10-02T07:00:00Z")?,
            }
            .to_string(),
        );
    }

    // Test case: The same instant written as 06:00Z or 08:00+02:00
    {
        assert_eq!(
            SearchRequest {
                city: "CPH".to_owned(),
                origin: "STOP-NORREPORT".to_owned(),
                destination: "STOP-AIRPORT".to_owned(),
                start_time: parse_date("2026-10-02T06:00:00Z")?,
                end_time: parse_date("2026-10-02T07:00:00Z")?,
            }
            .to_string(),
            SearchRequest {
                city: "CPH".to_owned(),
                origin: "STOP-NORREPORT".to_owned(),
                destination: "STOP-AIRPORT".to_owned(),
                start_time: parse_date("2026-10-02T08:00:00+02:00")?,
                end_time: parse_date("2026-10-02T07:00:00Z")?,
            }
            .to_string(),
        );
    }

    // Test case: Stop pairs A:B / C and A / B:C
    // ???

    Ok(())
}

async fn task_3(con: &mut Connection) -> anyhow::Result<()> {
    let mut searcher = MongoJourneySearch::new().await?;
    let q = search::SearchRequest {
        city: "CPH".to_owned(),
        origin: "STOP-NORREPORT".to_owned(),
        destination: "STOP-AIRPORT".to_owned(),
        start_time: parse_date("2026-10-02T06:00:00Z")?,
        end_time: parse_date("2026-10-02T07:00:00Z")?,
    };
    let journeys = searcher.fetch(&q).await?;

    assert_eq!(journeys.len(), 1);
    assert_eq!(journeys[0].trip_id, "LAB05-T-OK");

    let mut cache_searcher = CachedJourneySearch::new(&mut searcher, con);
    cache_searcher.fetch(&q).await?;
    cache_searcher.fetch(&q).await?;

    // Prints (assuming cold cache):
    // miss
    // mongo calls: 2
    // hit

    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = redis::Client::open("redis://127.0.0.1/")?;
    let mut con = client.get_connection()?;

    task_2(&mut con)?;
    task_3(&mut con).await?;

    Ok(())
}
