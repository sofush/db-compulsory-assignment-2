# Design decision

Add your sketch of the command/query paths and the tables they use.

Compare two designs in about 150 words. Explain your choice, what a cancellation
would update, and how a published plan keeps its original values. Mark the
transaction boundaries for booking and publication.

## Besvarelse

### Sketch af tabellerne

```mermaid
erDiagram

    routes {
        text id PK
        text short_name
    }

    trips {
        text id PK
        text route_id FK
        timestamptz scheduled_departure_utc
        text status
    }

    bookings {
        text request_id PK
        text trip_id FK
        timestamptz booked_at_utc
    }

    snapshots {
        text id PK
        timestamptz start_utc
        timestamptz end_utc
        timestamptz published_at_utc
    }

    snapshot_routes {
        text id PK
        text short_name
    }

    snapshot_trips {
        text id PK
        text route_id FK
        timestamptz scheduled_departure_utc
        text status
    }

    routes ||--o{ trips : has
    trips ||--o{ bookings : receives

    snapshots ||--o{ snapshot_routes : contains
    snapshots ||--o{ snapshot_trips : contains
```

### To designs

| Metode | CQRS ansvar | A. Direkte | B. Summary tabel |
| --- | --- | --- | --- |
| `ReadOverviewAsync(window)`        | Query    | Læser direkte fra routes og trips              | Læs fra Summary tabellerne |
| `CancelTripAsync(id)`              | Kommando | Opdater `trips.status`                         | Opdaterer `trips.status` og kræver opdatering af summary |
| `RenameRouteAsync(id, name)`       | Kommando | Opdater `routes.short_name`                    | Opdaterer `routes.short_name` og kræver opdatering af summary |
| `BookTripAsync(trip, request)`     | Kommando | Opretter en booking i `booking`                | Opretter en booking i `bookings` og kræver opdatering af summary |
| `PublishSnapshotAsync(id, window)` | Kommando | Kopierer relevante rækker fra `routes` og `trips` til `snapshots`, `snapshot_routes` og `snapshot_trips` | Opret eller opdater Summary tabeller |
| `ReadSnapshotAsync(id)`            | Query    | Læser de gemte værdier fra snapshot-tabellerne | Læs fra Summary tabellerne |

### Hvorfor A

Jeg vælger A frem for B, fordi løsning A er enklere. Ved en aflysning opdateres kun `trips.status`, og ved en omdøbning opdateres kun `routes.short_name`. Den næste læsning af oversigten viser automatisk de aktuelle værdier.

Når en plan publiceres, kopieres de relevante relevante rækker fra `routes` og `trips` til `snapshot_routes` og `snapshot_trips`. Dermed bevares de oprindelige værdier, selvom en rute senere omdøbes, eller en tur aflyses. En aflysning ændrer altså ikke allerede publicerede planer.

### Grænser for transaction

Booking: `BookTripAsync` funktionen udfører oprettelsen af en booking i en transaktion. Transaktionen sikrer, at bookingen enten gemmes fuldstændigt eller slet ikke gemmes.

Publicering: `PublishSnapshotAsync` funktionen udfører oprettelsen af snapshots i en transaktion. Dermed kan man ikke ende med et publiceret snapshot, hvor kun nogle af ruterne eller turene er blevet kopieret.
