# Compulsory Assignment 2

Setup and reset instructions:

```bash
# Setup
docker compose up -d

# Reset
docker compose down -v
docker compose up -d
```

## Where to find the work

### Lecture 1:

- [ER diagram](lecture-1/docs/er-diagram.png)
- [Queries](lecture-1/database/postgres/query/001_query.sql)

### Lecture 2: constraints and tests:

- [Constraints](lecture-2/database/postgres/migrations/011_ticketing_integrity.sql)
- [Tests](lecture-2/database/postgres/experiments/constraints_should_fail.sql)

### Lecture 3: reporting experiment and comparison:

- [Results](lecture-3/docs/evidence/results.md)
- [Comparison](lecture-3/docs/evidence/comparison.md)

### Lecture 4: migration stages and verification

- [Error](lecture-4/docs/error.md)
- [Migrations](lecture-4/database/postgres/migrations)
- [Experiment](lecture-4/database/postgres/experiments/lecture04)

### Lecture 5: NoSQL databases

- [Journey-search og queries](lecture-5/database/mongodb/lecture05/search.js)
- [Document boundary / alternativ model](lecture-5/database/mongodb/lecture05/alternative.js)
- [Håndtering af ændringer](lecture-5/database/mongodb/lecture05/updates.js)

### Lecture 6: Key-value stores

- [Cache implementering - search.rs](lecture-6/database/redis/lecture06/CacheLabRust/src/search.rs)
- [Cache implementering - main.rs](lecture-6/database/redis/lecture06/CacheLabRust/src/main.rs)
- [Dokumentation af task 2](lecture-6/docs/task-2.md)

### Lecture 7: Database design optimization

- [design.md](lecture-7/docs/design.md)
- [Read model](lecture-7/database/postgres/lecture07/03-read-model.sql)
- [Live Route](lecture-7/src/MobilityTicketing.Lecture07/Queries/LiveRouteOverviewQuery.cs)
- [Lazy Route](lecture-7/src/MobilityTicketing.Lecture07/Queries/LazyRouteOverviewQuery.cs)
- [Measurements](lecture-7/docs/evidence/lecture07/README.md)
- [Logs](lecture-7/docs/evidence/lecture07/logs/)

### Lecture 8: Query optimization

- [Departure query - kandidat](lecture-8/queries/candidate.sql)
- [Departure query - indexes](lecture-8/queries/indexes.sql)
- [Sammenligning](lecture-8/docs/evidence.md)

### Lecture 9: Transactions

- [Last-seat transaktion](lecture-9/sql/book.sql)
- [Samtidighed dokumentation](lecture-9/docs/evidence.md)
- [Løsningsvarianter](lecture-9/sql/variants)
- [Dokumentation af resultater](lecture-9/docs/evidence.md)
