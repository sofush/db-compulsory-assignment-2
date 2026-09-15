-- After expansion, use this query to choose a product ID for your test.
select id, code, price, currency from products order by code;

-- TODO: Write a function or parameterized insert that accepts a product ID.
-- Look up its code and store both references on the ticket.
-- Use old_writer.sql as a guide to the other required ticket fields.
-- Keep the agreed price as an input; do not copy the current catalogue price.
-- Test an unknown ID and a supplied code belonging to another product.

INSERT INTO tickets (
    id,
    user_id,
    trip_id,
    ticket_code,
    status,
    product_id,
    valid_from_utc,
    valid_to_utc,
    price,
    currency,
    product_code
)
SELECT
    :ticket_id,
    t.user_id,
    t.trip_id,
    :ticket_code,
    t.status,
    p.id,
    t.valid_from_utc,
    t.valid_to_utc,
    t.price,
    t.currency,
    p.code
FROM tickets t
         JOIN products p
              ON p.id = :product_id
WHERE t.id = 'TICKET-1';

