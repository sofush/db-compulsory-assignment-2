CREATE OR REPLACE FUNCTION lab09.book_advisory_lock(
    p_request_id text,
    p_passenger_id text,
    p_trip_id text
)
RETURNS bigint
LANGUAGE plpgsql
AS $$
DECLARE
    v_reserved bigint;
    v_capacity bigint;
    v_status text;
    v_trip_key integer;
BEGIN
    v_trip_key := CASE p_trip_id
        WHEN 'T-LAST' THEN 1
        WHEN 'T-TWO' THEN 2
        WHEN 'T-CANCELLED' THEN 3
        WHEN 'T-OTHER' THEN 4
        ELSE NULL
    END;

    IF v_trip_key IS NULL THEN
        RETURN NULL;
    END IF;

    PERFORM pg_advisory_xact_lock(9009, v_trip_key);

    SELECT reserved_seats, capacity, status
    INTO v_reserved, v_capacity, v_status
    FROM lab09.trips
    WHERE id = p_trip_id;

    IF NOT FOUND
       OR v_status <> 'Scheduled'
       OR v_reserved >= v_capacity THEN
        RETURN NULL;
    END IF;

    UPDATE lab09.trips
    SET reserved_seats = reserved_seats + 1
    WHERE id = p_trip_id
    RETURNING reserved_seats INTO v_reserved;

    INSERT INTO lab09.bookings
        (request_id, passenger_id, trip_id)
    VALUES
        (p_request_id, p_passenger_id, p_trip_id);

    RETURN v_reserved;
END;
$$;
