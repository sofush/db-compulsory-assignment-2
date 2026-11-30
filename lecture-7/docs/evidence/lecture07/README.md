# Results

| Data size | Read | Executed commands | Route entities | Trip entities | SQL log |
| --- | --- | ---: | ---: | ---: | --- |
| 4 routes / 9 trips | Baseline | 5 | 4 | 9 | [baseline-4x9.sql](logs/baseline-4x9.sql) |
| 4 routes / 9 trips | Live board | 1 | 0 | 0 | [live-4x9.sql](logs/live-4x9.sql) |
| 200 routes / 100,000 trips | Baseline | 201 | 200 | 100,000 | [baseline-200x100000.sql](logs/baseline-200x100000.sql) |
| 200 routes / 100,000 trips | Live board | 1 | 0 | 0 | [live-200x100000.sql](logs/live-200x100000.sql) |

Show the cancellation, rename, rejected booking and unchanged snapshot. Link to the output and your tests. Put the design sketch and a short explanation in `docs/design.md`.
