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

# Optimistic check: Explain why a failed optimistic check does not necessarily mean that the trip is full.

B opdatere ikke rækken, da den tjekker "AND reserved_seats = :observed". Det betyder ikke, at der ikke er flere pladser tilbage, og den kan sagtens prøve igen.

# Optimistic check: Compare waiting and retries with the conditional-update version.

Med "waiting and retries", læses reserved_seats af SELECT i stedet for UPDATE, hvilket betyder, at databasen kan afvikle begge queries samtidigt.

Databasen bliver stadig nød til at bruge en row-level lås ved UPDATE-delen.

# Optimistic check: Explain what it would fail to detect if the count changed and later returned to its original value.

Denne løsning kan ikke opdage, hvis der sker en optælling og en nedtælling i mellem SELECT og UPDATE.

# Optimistic check: How would a version column, incremented on every relevant change, alter that check?

En version kolonne, hvis værdi kun stiger (ingen nedtælling) vil løse problemet, da værdien aldrig vender tilbage til en gammel værdi.

# Repeatable read: trin 1

Fejl:

ERROR:  40001: could not serialize access due to concurrent update
LOCATION:  ExecUpdate, nodeModifyTable.c:2415

# Repeatable read: trin 2 - Explain why retrying only the failed statement with the old value is insufficient.

Efter rollback og ny transaction, opstår der ikke nogen fejl, da den bruger værdier der er hentet efter transaktion A allerede er udført.

# Repeatable read: trin 3 - Record the result and demonstrate a retry of the whole transaction.

A:

```sql
BEGIN ISOLATION LEVEL SERIALIZABLE;

SELECT reserved_seats, capacity
FROM lab09.trips
WHERE id = 'T-TWO';
```

B:

```sql
BEGIN ISOLATION LEVEL SERIALIZABLE;

SELECT reserved_seats, capacity
FROM lab09.trips
WHERE id = 'T-TWO';
```

A:

```sql
UPDATE lab09.trips
SET reserved_seats = reserved_seats + 1
WHERE id = 'T-TWO'
  AND reserved_seats < capacity;

COMMIT;
```

A får resultatet:

UPDATE 1
COMMIT

B:

```sql
UPDATE lab09.trips
SET reserved_seats = reserved_seats + 1
WHERE id = 'T-TWO'
  AND reserved_seats < capacity;
```

B får fejlen:

ERROR:  40001: could not serialize access due to concurrent update
LOCATION:  ExecUpdate, nodeModifyTable.c:2415

B kan nu prøve igen med en helt ny transaktion:

```sql
ROLLBACK;

BEGIN ISOLATION LEVEL SERIALIZABLE;

SELECT reserved_seats, capacity, status
FROM lab09.trips
WHERE id = 'T-TWO';

UPDATE lab09.trips
SET reserved_seats = reserved_seats + 1
WHERE id = 'T-TWO'
  AND status = 'Scheduled'
  AND reserved_seats < capacity
RETURNING reserved_seats;

COMMIT;
```

Hvilket giver:

```
 reserved_seats | capacity |  status
----------------+----------+-----------
              1 |        2 | Scheduled
(1 row)

 reserved_seats
----------------
              2
(1 row)
```

# Repeatable read: trin 4 - Explain why these two tests may look alike even though the isolation levels offer different guarantees.

Postgres dokumentation forklarer:

"In fact, this isolation level works exactly the same as Repeatable Read except that it also monitors for conditions which could make execution of a concurrent set of serializable transactions behave in a manner inconsistent with all possible serial (one at a time) executions of those transactions."

Det vil sige, at Postgres garanterer, at resultatet af en SERIALIZABLE transaktion giver samme resultat, som hvis man havde afviklet hvert statement et af gangen.

Med Repeatable Read kan der opstå write skew (f.eks. hvor A og B læser en værdi, og opdaterer forskellige rækker ud fra resultatet).

Serializable forhindrer write skew.

# Repeated requests: Explain why a unique request ID does not stop two different requests from booking the last seat.

Hvis to requests bruger forskellige ID-værdier, er der intet der forhindre en unsafe-reader eller unsafe-writer i, at tilføje bookings samtidigt.

# Repeated requests: Also explain why checking for an existing ID before inserting is insufficient without a database constraint.

Ved en sekvens som:

A tjekker om request-123 findes. Det gør den ikke.

B tjekker om request-123 findes. Det gør den stadig ikke.

A indsætter bookingen.

B forsøger at indsætte den samme request.

Kan to bookings oprettes for det samme sæde, hvis ikke der er en database constraint.

Hvis der er et UNIQUE constraint til stede, ville en af de to requests fejle.
