-- Query 1: upcoming trips
select
    t.id,
    t.scheduled_departure_utc,
    t.status
from trips t
where t.route_id = :route_id
  and t.scheduled_departure_utc >= :after_utc
order by t.scheduled_departure_utc
limit 20;

-- Query 2: ordered route stops
select r.route_id, r.stop_id, s.name
from route_stops r
join stops s on r.stop_id = s.id
where r.route_id = :route_id
order by stop_sequence;

-- Query 3: routes and trip count, including routes with zero trips
select r.id, count(t) as trip_count
from routes r
left join trips t
    on r.id = t.route_id
    and t.status = 'scheduled'
group by r.id
order by trip_count;
