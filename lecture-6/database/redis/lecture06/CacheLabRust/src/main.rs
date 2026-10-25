use std::{
    sync::{
        Arc,
        atomic::{
            AtomicUsize,
            Ordering::{
                self,
                Relaxed,
            },
        },
    },
    time::{
        Duration,
        Instant,
    },
};

use chrono::Utc;
use redis::{
    Commands,
    Connection,
};
use tokio::task::JoinSet;

use crate::search::{
    CachedJourneySearch,
    CachedValue,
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

async fn task_4(con: &mut Connection) -> anyhow::Result<()> {
    // Test A: Repeat a search
    let morning = search::SearchRequest {
        city: "CPH".to_owned(),
        origin: "STOP-NORREPORT".to_owned(),
        destination: "STOP-AIRPORT".to_owned(),
        start_time: parse_date("2026-10-02T06:00:00Z")?,
        end_time: parse_date("2026-10-02T07:00:00Z")?,
    };
    let evening = search::SearchRequest {
        city: "CPH".to_owned(),
        origin: "STOP-NORREPORT".to_owned(),
        destination: "STOP-AIRPORT".to_owned(),
        start_time: parse_date("2026-10-02T18:00:00Z")?,
        end_time: parse_date("2026-10-02T19:00:00Z")?,
    };
    let _ = con.del::<String, ()>(morning.to_string());

    let timer = Instant::now();
    let mut searcher = MongoJourneySearch::new().await?;

    for _ in 0..2 {
        let mut cache_searcher = CachedJourneySearch::new(&mut searcher, con);
        let CachedValue { journeys, .. } =
            cache_searcher.fetch(&morning).await?;
        assert_eq!(journeys.len(), 1);
        assert_eq!(journeys[0].trip_id, "LAB05-T-OK");
        assert_eq!(searcher.calls(), 1);
    }
    println!("Task 4, test A elapsed time: {:?}", timer.elapsed());

    // Test B: Cache an empty result
    let _ = con.del::<String, ()>(evening.to_string());
    let timer = Instant::now();
    let mut searcher = MongoJourneySearch::new().await?;

    for _ in 0..2 {
        let mut cache_searcher = CachedJourneySearch::new(&mut searcher, con);
        let CachedValue { journeys, .. } =
            cache_searcher.fetch(&evening).await?;
        assert_eq!(journeys.len(), 0);
        assert_eq!(searcher.calls(), 1);
    }
    println!("Task 4, test B elapsed time: {:?}", timer.elapsed());

    // Test C: Expire a result
    let timer = Instant::now();
    let mut searcher = MongoJourneySearch::new().await?;

    {
        let journeys = searcher.fetch(&morning).await?;
        let ttl = 1;
        let () = con
            .set_ex(
                morning.to_string(),
                serde_json::to_string(&journeys).unwrap(),
                ttl,
            )
            .map_err(|e| anyhow::anyhow!(e))?;

        println!("Task 4, test C: sleeping...");
        tokio::time::sleep(Duration::from_secs(ttl + 1)).await;

        let mut cache_searcher = CachedJourneySearch::new(&mut searcher, con);
        let CachedValue { journeys, .. } =
            cache_searcher.fetch(&evening).await?;
        assert_eq!(journeys.len(), 0);
        assert_eq!(searcher.calls(), 1);
    }
    println!("Task 4, test C elapsed time: {:?}", timer.elapsed());

    // Test D: Store an invalid value
    let timer = Instant::now();
    let mut searcher = MongoJourneySearch::new().await?;

    {
        let value = "not-json";
        let ttl = 1;
        let () = con
            .set_ex(morning.to_string(), &value, ttl)
            .map_err(|e| anyhow::anyhow!(e))?;

        let mut cache_searcher = CachedJourneySearch::new(&mut searcher, con);
        let res = cache_searcher.fetch(&morning).await;
        assert!(res.is_err());

        let value = serde_json::to_string(&CachedValue {
            schema_version: "invalid-version".to_string(),
            cached_at: chrono::Utc::now(),
            journeys: vec![],
        })
        .unwrap();
        let ttl = 1;
        let () = con
            .set_ex(morning.to_string(), &value, ttl)
            .map_err(|e| anyhow::anyhow!(e))?;

        let mut cache_searcher = CachedJourneySearch::new(&mut searcher, con);
        let CachedValue {
            journeys,
            schema_version,
            ..
        } = cache_searcher.fetch(&morning).await?;
        assert_eq!(schema_version, "invalid-version");
        assert_eq!(journeys.len(), 0);
        assert_eq!(searcher.calls(), 0);
    }
    println!("Task 4, test D elapsed time: {:?}", timer.elapsed());

    Ok(())
}

async fn task_5(con: &mut Connection) -> anyhow::Result<()> {
    let morning = search::SearchRequest {
        city: "CPH".to_owned(),
        origin: "STOP-NORREPORT".to_owned(),
        destination: "STOP-AIRPORT".to_owned(),
        start_time: parse_date("2026-10-02T06:00:00Z")?,
        end_time: parse_date("2026-10-02T07:00:00Z")?,
    };

    // Step 1
    let _ = con.del::<String, ()>(morning.to_string());
    let mut searcher = MongoJourneySearch::new().await?;

    // Step 2-3
    {
        let mut cache_searcher =
            CachedJourneySearch::new_ex(&mut searcher, con, 5 * 60);

        let CachedValue { journeys, .. } =
            cache_searcher.fetch(&morning).await?;
        assert_eq!(journeys.len(), 1);
    }

    // Step 4
    searcher.cancel_trips().await?;

    // Step 5
    let journeys = searcher.fetch(&morning).await?;
    assert_eq!(journeys.len(), 0);

    // Step 6
    {
        let mut cache_searcher = CachedJourneySearch::new(&mut searcher, con);
        let CachedValue { journeys, .. } =
            cache_searcher.fetch(&morning).await?;
        assert_eq!(journeys.len(), 1);
    }

    // Step 7
    let _ = con.del::<String, ()>(morning.to_string());

    // Step 8
    {
        let mut cache_searcher = CachedJourneySearch::new(&mut searcher, con);
        let CachedValue { journeys, .. } =
            cache_searcher.fetch(&morning).await?;
        assert_eq!(journeys.len(), 0);
    }

    // Explain:
    // What the passenger saw before and after deletion
    // Svar: 1) Før sletning: En cachet rejse, der fremstod som 'Scheduled' men faktisk ikke var det
    //       2) Efter sletning: Den faktiske/opdaterede værdi
    //
    // What would happen if MongoDB had not yet received the cancellation
    // Svar: ??
    //
    // Why an in-progress search could write an old result back after deletion
    // Svar: Hvis nøglen slettes, hvorefter en søgning opdaterer indsætter en gammel værdi (f.eks. som
    // et resultat af en langsom query), kan et gammelt resultat sættes ind i cachen ved fejl

    Ok(())
}

async fn task_7(con: &mut Connection) -> anyhow::Result<()> {
    let morning = search::SearchRequest {
        city: "CPH".to_owned(),
        origin: "STOP-NORREPORT".to_owned(),
        destination: "STOP-AIRPORT".to_owned(),
        start_time: parse_date("2026-10-02T06:00:00Z")?,
        end_time: parse_date("2026-10-02T07:00:00Z")?,
    };

    // Step 1
    let _ = con.del::<String, ()>(morning.to_string());

    for i in 0..2 {
        let timer = Instant::now();
        let mut set = JoinSet::new();
        let calls = Arc::new(AtomicUsize::new(0));

        for _ in 0..10 {
            let client = redis::Client::open("redis://127.0.0.1/")?;
            let mut con = client.get_connection()?;
            let key = morning.clone();
            let calls = calls.clone();

            // Step 3
            set.spawn(async move {
                let mut searcher = MongoJourneySearch::new().await.unwrap();

                // Step 2
                searcher.set_delay_milliseconds(200);

                let mut cache_searcher =
                    CachedJourneySearch::new(&mut searcher, &mut con);

                let _ = cache_searcher.fetch(&key).await;

                // Step 4
                calls.fetch_add(searcher.calls(), Ordering::SeqCst);
            });
        }

        set.join_all().await;

        let status = if i == 0 { "first run" } else { "second run" };
        println!(
            "Task 7, {status}, calls to MongoDB: {}",
            calls.load(Ordering::Relaxed)
        );
        println!("Task 7, {status}, time elapsed: {:?}", timer.elapsed());
    }

    // miss (x10)
    // Task 7, first run, calls to MongoDB: 10
    // Task 7, first run, time elapsed: 204.656505ms
    // hit (x10)
    // Task 7, second run, calls to MongoDB: 0
    // Task 7, second run, time elapsed: 1.888267ms
    //
    // Why can the first batch query MongoDB more than once? Explain what the requests might be doing at the same time.
    // Svar: Hver query tager mindst 200ms, hvilket vil sige, at alle forespørgsler finder ingen
    // cachede resultater inden MongoDB forespørgslerne rammes.
    Ok(())
}

async fn task_8(con: &mut Connection) -> anyhow::Result<()> {
    // $ docker compose exec -T redis redis-cli SET availability:LAB06:TRIP-ONE 0 EX 60
    //   docker compose exec -T redis redis-cli SET availability:LAB06:TRIP-TWO 10 EX 60
    // OK
    // OK
    //
    // $ docker compose exec -T redis redis-cli GET availability:LAB06:TRIP-ONE
    //   docker compose exec -T redis redis-cli GET availability:LAB06:TRIP-TWO
    // 0
    // 10
    //
    // $ docker compose exec -T redis redis-cli DEL availability:LAB06:TRIP-ONE
    // 1
    //
    // $ docker compose exec -T redis redis-cli GET availability:LAB06:TRIP-ONE
    //   docker compose exec -T redis redis-cli GET availability:LAB06:TRIP-TWO
    //
    // 10

    // Explain the difference between a missing value and a stored zero.
    // Svar: en manglende værdi vil sige, at nøglen ikke findes. Et nul er en ægte værdi.

    // $ docker compose exec -T redis redis-cli SET availability:LAB06:TRIP-ONE 1 EX 60
    //   docker compose exec -T redis redis-cli --eval /scripts/lecture06/decrement_if_positive.lua availability:LAB06:TRIP-ONE
    //   docker compose exec -T redis redis-cli --eval /scripts/lecture06/decrement_if_positive.lua availability:LAB06:TRIP-ONE
    // OK
    // 0
    // -1

    // $ docker compose exec -T redis redis-cli DEL availability:LAB06:TRIP-ONE
    //   docker compose exec -T redis redis-cli --eval /scripts/lecture06/decrement_if_positive.lua availability:LAB06:TRIP-ONE
    // 1
    // availability unknown

    // Did the script reserve a seat in PostgreSQL, create a ticket or take a payment?
    // Svar: Scriptet ændrer kun værdier i cachen, ikke i Postgres
    //
    // Explain the difference between changing a Redis counter safely and completing a ticket purchase.
    // Svar: ??

    Ok(())
}

async fn task_9(con: &mut Connection) -> anyhow::Result<()> {
    // Would you use these expiry times?
    // Data 	                Proposed expiry
    // Search results 	        30 minutes
    // Route/day seat counts 	8 hours
    // Route information 	24 hours
    // Stop information 	24 hours

    // Svar: Det kommer an på implementeringen og kravene, men umiddelbart vil
    // jeg synes at det er for lang tid

    todo!()
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = redis::Client::open("redis://127.0.0.1/")?;
    let mut con = client.get_connection()?;

    // task_2(&mut con)?;
    // task_3(&mut con).await?;
    // task_4(&mut con).await?;
    // task_5(&mut con).await?;
    // task_7(&mut con).await?;
    task_8(&mut con).await?;

    Ok(())
}
