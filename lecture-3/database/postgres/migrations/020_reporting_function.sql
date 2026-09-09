-- Copy this file to 020_reporting_function.sql and apply it.
-- A function centralises the read logic but does not store an aggregate result.

create or replace function captured_revenue_for_day(
    requested_date date
)
returns table (
    captured_operator text,
    captured_date date,
    captured_amount numeric,
    captured_payments bigint
)
language sql
stable
as $$
    select
        r.operator_id,
        p.created_utc::date as revenue_date,
        sum(p.amount) as captured_amount,
        count(*) as captured_payments
    from payments p
             join tickets t on t.id = p.ticket_id
             join trips tr on tr.id = t.trip_id
             join routes r on r.id = tr.route_id
    where p.status = 'Captured'
    group by r.operator_id, p.created_utc::date
    order by r.operator_id, p.created_utc::date;
$$;

select * from captured_revenue_for_day('2026-04-29'::date)
