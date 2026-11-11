CREATE OR REPLACE FUNCTION lab09.book_optimistic(
    p_request_id text,
    p_passenger_id text,
    p_trip_id text
)
RETURNS bigint
LANGUAGE plpgsql
AS $$
DECLARE
    v_observed bigint;
    v_reserved bigint;
BEGIN
    SELECT reserved_seats
    INTO v_observed
    FROM lab09.trips
    WHERE id = p_trip_id
      AND status = 'Scheduled'
      AND reserved_seats < capacity;

    IF NOT FOUND THEN
        RETURN NULL;
    END IF;

    UPDATE lab09.trips
    SET reserved_seats = reserved_seats + 1
    WHERE id = p_trip_id
      AND status = 'Scheduled'
      AND reserved_seats = v_observed
      AND reserved_seats < capacity
    RETURNING reserved_seats INTO v_reserved;

    IF NOT FOUND THEN
        RETURN NULL;
    END IF;

    INSERT INTO lab09.bookings
        (request_id, passenger_id, trip_id)
    VALUES
        (p_request_id, p_passenger_id, p_trip_id);

    RETURN v_reserved;
END;
$$;
