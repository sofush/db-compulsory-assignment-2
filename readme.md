# Compulsory Assignment 1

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
