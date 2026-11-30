create table lab07.snapshots (
    id text primary key,
    from_utc timestamptz not null,
    to_utc timestamptz not null,
    published_at_utc timestamptz not null,
    constraint snapshots_window check (to_utc > from_utc)
);

create table lab07.snapshot_routes (
    snapshot_id text not null references lab07.snapshots(id) on delete cascade,
    id text not null,
    short_name text not null,
    primary key (snapshot_id, id)
);

create table lab07.snapshot_trips (
    snapshot_id text not null references lab07.snapshots(id) on delete cascade,
    id text not null,
    route_id text not null,
    scheduled_departure_utc timestamptz not null,
    status text not null,
    primary key (snapshot_id, id)
);

create index snapshot_trips_window on lab07.snapshot_trips(snapshot_id, route_id, scheduled_departure_utc) include (status);
