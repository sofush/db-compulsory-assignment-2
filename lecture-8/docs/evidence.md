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
| October count | Index Only Scan på `validations_plain_pkey` med interval på `validated_utc`. 40889 rækker, 198 buffere. 3.556 ms. | Kun `validations_oct` (Seq Scan med samme intervalfilter). 40889 rækker, 261 buffere. 3.951 ms. | Ja, begge finder 40889 events |
| Ticket 100 history | Seq Scan på `validations_plain` med filter `ticket_id = 100`. 119988 rækker frasorteret, 12 matchet. Quicksort. 771 buffere. 3.207 ms. | `validations_sep`, `validations_oct` og `validations_nov` (Append over 3 Seq Scans med filter `ticket_id = 100`). 12 matchet. Quicksort. 766 buffere. 3.201 ms. | Ja, begge finder 12 events |

Would you choose monthly partitions for reporting, ticket support, or monthly retention? Refer to the plans.

Månedlig retention og månedsrapportering, fordi oktober-tællingen kun læser `validations_oct`. Ikke ticket support, da ticket 100 stadig scanner alle tre partitioner.
