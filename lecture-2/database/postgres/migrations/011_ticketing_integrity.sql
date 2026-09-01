begin;

alter table trips
    alter column capacity set not null,
    alter column reserved_seats set not null,
    add constraint trips_capacity_non_negative
        check (capacity >= 0),
    add constraint trips_reserved_seats_valid
        check (reserved_seats between 0 and capacity);

alter table tickets
    add constraint tickets_user_fk
        foreign key (user_id) references users(id),
    add constraint tickets_trip_fk
        foreign key (trip_id) references trips(id),
    add constraint tickets_valid_time_window
        check (valid_from_utc <= valid_to_utc),
    add constraint tickets_ticket_code_unique
        unique (ticket_code),
    add constraint tickets_valid_status_variant
        check (status in ('Active', 'Validated'));

alter table products
    add constraint products_positive_price
        check (price >= 0);

alter table payments
    add constraint payments_ticket_fk
        foreign key (ticket_id) references tickets(id),
    add constraint payments_unique_external_payment_reference
        unique (external_payment_reference);

alter table tickets
    add constraint tickets_unique_id_code
        unique (id, ticket_code);

alter table validations
    add constraint validations_ticket_fk
        foreign key (ticket_id, ticket_code) references tickets(id, ticket_code);

commit;
