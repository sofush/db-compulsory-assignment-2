-- Your implementation goes here. Run `bash /lab/run.sh load` after editing.
-- The function runs in the caller's transaction; do not COMMIT inside it.
CREATE OR REPLACE FUNCTION lab09.book(
    p_request_id text,
    p_passenger_id text,
    p_trip_id text
)
RETURNS bigint
LANGUAGE plpgsql
AS $$
DECLARE
    v_booking_id bigint;
    v_existing_passenger text;
    v_existing_trip text;
    v_reserved_seats bigint;
BEGIN
    PERFORM pg_advisory_xact_lock(
        hashtextextended(p_request_id, 0)
    );

    -- Tjek om en booking med denne request_id allerede eksisterer
    SELECT id, passenger_id, trip_id
    INTO v_booking_id, v_existing_passenger, v_existing_trip
    FROM lab09.bookings
    WHERE request_id = p_request_id;

    IF FOUND THEN
        IF v_existing_passenger <> p_passenger_id OR v_existing_trip <> p_trip_id THEN
            RAISE EXCEPTION
                'Request ID % already exists with different booking details',
                p_request_id;
        END IF;

        RETURN v_booking_id;
    END IF;

    -- Opdater trips og bookings 
    BEGIN
        UPDATE lab09.trips
        SET reserved_seats = reserved_seats + 1
        WHERE id = p_trip_id
          AND status = 'Scheduled'
          AND reserved_seats < capacity
        RETURNING reserved_seats INTO v_reserved_seats;

        IF NOT FOUND THEN
            RETURN NULL;
        END IF;

        INSERT INTO lab09.bookings
            (request_id, passenger_id, trip_id)
        VALUES
            (p_request_id, p_passenger_id, p_trip_id)
        RETURNING id INTO v_booking_id;

        RETURN v_booking_id;
    EXCEPTION
        -- Hvis en applikation indsætter værdier direkte uden at bruge denne funktion
        -- (mere specifikt låsen), vil ovenstående statement løbe ind i "uniqueness violation"
        -- fejl pga. UNIQUE constraint på request_id.
        WHEN unique_violation THEN
            SELECT id, passenger_id, trip_id
            INTO v_booking_id, v_existing_passenger, v_existing_trip
            FROM lab09.bookings
            WHERE request_id = p_request_id;

            IF NOT FOUND THEN
                RAISE;
            END IF;

            IF v_existing_passenger <> p_passenger_id OR v_existing_trip <> p_trip_id THEN
                RAISE EXCEPTION
                    'Request ID % already exists with different booking details',
                    p_request_id;
            END IF;

            RETURN v_booking_id;
    END;
END;
$$;
