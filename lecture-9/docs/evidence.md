# Explain why two committed bookings can coexist with a reserved-seat count of one.

Hver instans læser:

```sql
mobility_l09=*# \i /lab/sql/unsafe-read.sql
Observed reserved_seats=0; can_book=t
```

De optæller begge reserved_seats (hvis værdi er nul) til 1.

# Explain why BEGIN and COMMIT did not prevent this result, and why the counter's CHECK constraint accepted it.

```sql
CHECK (reserved_seats >= 0 AND reserved_seats <= capacity)
```

Denne constraint holder, da reserved_seats <= capacity er sandt (begge har en værdi på 1).

# Efter "SET reserved_seats = reserved_seats + 1"

mobility_l09=*# \i /lab/sql/variants/unsafe-write-fixed-reserved-seats.sql
psql:/lab/sql/variants/unsafe-write-fixed-reserved-seats.sql:6: ERROR:  23514: new row for relation "trips" violates check constraint "trips_check"
DETAIL:  Failing row contains (T-LAST, Scheduled, 1, 2).
SCHEMA NAME:  lab09
TABLE NAME:  trips
CONSTRAINT NAME:  trips_check
LOCATION:  ExecConstraints, execMain.c:2074

# Explain which statement makes the capacity decision. Why is reading availability first insufficient? Does a conditional update avoid waiting for another writer? What can a zero-row result tell you, and what can it not distinguish?

Postgres bruger en row-level lås, så klient B skal vente på, at klient A afslutter ved enten COMMIT; eller ROLLBACK;

En NULL-værdi fortæller, at reserved_seats ikke blev opdateret (kan skyldes trip id, trip status, eller kapaciteten).

# Row lock: Which operations wait?

B venter på A, hvis de begge prøver at skrive til den samme række.

# Table lock: What concurrency do you lose even though the passengers want different trips?

Hvis A låser hele tabellen, vil B skulle vente på A, selvom B forsøger at skrive til en helt anden række end A.

# Advisory lock: Can the lock protect code that ignores the convention?

Nej, en advisory lock kan ikke forhindre kode i at skrive til tabellen.
