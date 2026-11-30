using Microsoft.EntityFrameworkCore;
using MobilityTicketing.Lecture07.Contracts;
using MobilityTicketing.Lecture07.Data;

namespace MobilityTicketing.Lecture07.Commands;

public static class BookTripCommand
{
    public static Task<BookingResult> ExecuteAsync(
        string connection, string tripId, string requestId, TimeProvider clock, CancellationToken ct = default)
    {
        DatabaseSession.RequireText(tripId, "Trip ID");
        DatabaseSession.RequireText(requestId, "Request ID");

        return DatabaseSession.WriteAsync(connection, "booking:" + requestId, async db =>
        {
            var existing = await db.Bookings.AsNoTracking()
                .SingleOrDefaultAsync(b => b.RequestId == requestId, ct);

            if (existing is not null)
            {
                var receipt = new BookingReceipt(existing.RequestId, existing.TripId, existing.BookedAtUtc);

                return existing.TripId == tripId
                    ? new BookingResult(BookingStatus.AlreadyBooked, receipt)
                    : new BookingResult(BookingStatus.RequestConflict);
            }

            var trip = await DatabaseSession.LockTripAsync(db, tripId, ct);

            if (trip is null)
                return new BookingResult(BookingStatus.NotFound);

            if (trip.Status != "Scheduled")
                return new BookingResult(BookingStatus.Cancelled);

            var bookedAt = ClockTime.UtcNow(clock);

            db.Bookings.Add(new Booking
            {
                RequestId = requestId,
                TripId = tripId,
                BookedAtUtc = bookedAt
            });

            return new BookingResult(BookingStatus.Booked, new BookingReceipt(requestId, tripId, bookedAt));
        }, ct);
    }
}
