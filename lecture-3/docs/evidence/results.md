# Results

## Results from a direct SQL query

### Baseline

| case\_name | operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- | :--- |
| baseline | OP-BUS | 2026-04-29 | 36 | 1 |
| baseline | OP-METRO | 2026-04-29 | 36 | 1 |

### Captured payment insert

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 72 | 2 |

### Failed payment insert

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 72 | 2 |

### Update status from Failed to Captured

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 122 | 3 |

### Delete payment

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 72 | 2 |

### Duplicate payment

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 108 | 3 |

## Results from a user-defined function

### Baseline

| case\_name | operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- | :--- |
| baseline | OP-BUS | 2026-04-29 | 36 | 1 |
| baseline | OP-METRO | 2026-04-29 | 36 | 1 |

### Captured payment insert

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 72 | 2 |

### Failed payment insert

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 72 | 2 |

### Update status from Failed to Captured

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 122 | 3 |

### Delete payment

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 72 | 2 |

### Duplicate payment

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 108 | 3 |

## Results from a materialized view

### Baseline

| case\_name | operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- | :--- |
| baseline | OP-BUS | 2026-04-29 | 36 | 1 |
| baseline | OP-METRO | 2026-04-29 | 36 | 1 |

### Captured payment insert

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 36 | 1 |

### Failed payment insert

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 36 | 1 |

### Update status from Failed to Captured

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 36 | 1 |

### Delete payment

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 36 | 1 |

### Duplicate payment

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-BUS | 2026-04-29 | 36 | 1 |
| OP-METRO | 2026-04-29 | 36 | 1 |

## Results from trigger-maintained summary

### Baseline

| case\_name | operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- | :--- |
| baseline | OP-BUS | 2026-04-29 | 36 | 1 |
| baseline | OP-METRO | 2026-04-29 | 36 | 1 |

### Captured payment insert

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-METRO | 2026-04-29 | 36 | 1 |

### Failed payment insert

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-METRO | 2026-04-29 | 36 | 1 |

### Update status from Failed to Captured

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-METRO | 2026-04-29 | 36 | 1 |

### Delete payment

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-METRO | 2026-04-29 | 36 | 1 |

### Duplicate payment

| operator\_id | revenue\_date | captured\_amount | captured\_payments |
| :--- | :--- | :--- | :--- |
| OP-METRO | 2026-04-29 | 72 | 2 |

