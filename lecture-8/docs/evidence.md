# Query optimization notes

Use the `Execution Time` from each of the five measured plans. Sort the five values to find the median. Record the smallest and largest as the range.

| Route | Query / active index | Median ms | Range ms | Scan / filter / sort observation | Top-node shared hit / read buffers | Check passes? |
| --- | --- | --- | --- | --- | --- | --- |
| R-7 | Baseline / primary key only | 5.018ms | 0.238ms | Sequential Scan. 119970 rows filtered, 38 matched. Quicksort. | 1007 | Yes |
| R-7 | Rewrite / primary key only | 4.249ms | 0.472ms | Sequential Scan. 119970 rows filtered, 38 matched. Quicksort. | 1007 | Yes |
| R-7 | Rewrite / route-only index | 1.037ms | 0.184ms | Bitmap Heap / Index Scan. 3299 rows filtered, 38 matched. Quicksort. | 1011 | Yes |
| R-7 | Rewrite / chosen index | 0.073ms | 0.009ms | Index Scan. 0 rows filtered, 20 matched. No sorting. | 23 | Yes |
| R-0 | Baseline / primary key only | 10.397ms | 0.555ms | Sequential Scan. 119017 rows filtered, 991 matched. Top-N heapsort. | 1007 | Yes |
| R-0 | Rewrite / primary key only | 4.294ms | 0.255ms | Sequential Scan. 119017 rows filtered, 991 matched. Top-N heapsort. | 1007 | Yes |
| R-0 | Rewrite / route-only index | 4.411ms | 0.087ms | Sequential Scan. 119017 rows filtered, 991 matched. Top-N heapsort. | 1007 | Yes |
| R-0 | Rewrite / chosen index | 0.069ms | 0.033ms | Index Scan. 0 rows filtered, 20 matched. No sorting. | 24 | Yes |

## Keep or remove?

- Index sizes: route-only 832 kB; chosen index 4408 kB
- Index to keep: chosen index
- One result that supports the decision: Stor forbedring i "Query / active index" tid
- One alternative rejected, and why: route-only, da den er meget langsommere. Den spare lidt plads (832 kB vs 4408 kB), men er over 10 gange langsommere.
- What changes when a scheduled departure is inserted, rescheduled or cancelled? Inserts kan blive langsommere, da databasen skal opdatere indexet.
- Your AI prompt:
- One AI suggestion accepted, changed or rejected, and the check that decided it:

## Partitioning

| Read | Plain-table plan | Partitions actually accessed | Same result? |
| --- | --- | --- | --- |
| October count | | | |
| Ticket 100 history | | | |

Would you choose monthly partitions for reporting, ticket support, or monthly retention? Refer to the plans.
