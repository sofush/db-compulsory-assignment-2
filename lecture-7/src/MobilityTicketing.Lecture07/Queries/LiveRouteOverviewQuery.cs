using Microsoft.EntityFrameworkCore;
using MobilityTicketing.Lecture07.Contracts;
using MobilityTicketing.Lecture07.Data;

namespace MobilityTicketing.Lecture07.Queries;

public static class LiveRouteOverviewQuery
{
    public static async Task<List<RouteOverviewDto>> ExecuteAsync(
        LectureDbContext db, TimeWindow window, CancellationToken ct = default)
    {
        window.Validate();

        var departures = db.Trips.Where(t =>
            t.Status == "Scheduled" &&
            t.DepartureUtc >= window.FromUtc &&
            t.DepartureUtc < window.ToUtc);

        return await db.Routes
            .OrderBy(r => r.Id)
            .GroupJoin(departures, r => r.Id, t => t.RouteId,
                (r, trips) => new RouteOverviewDto(
                    r.Id,
                    r.Name,
                    trips.Count(),
                    trips.Min(t => (DateTime?)t.DepartureUtc)))
            .ToListAsync(ct);
    }
}
