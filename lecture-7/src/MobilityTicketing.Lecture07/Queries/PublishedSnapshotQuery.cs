using Microsoft.EntityFrameworkCore;
using MobilityTicketing.Lecture07.Contracts;
using MobilityTicketing.Lecture07.Data;

namespace MobilityTicketing.Lecture07.Queries;

public static class PublishedSnapshotQuery
{
    public static async Task<PublishedSnapshot> ExecuteAsync(
        LectureDbContext db, string snapshotId, CancellationToken ct = default)
    {
        DatabaseSession.RequireText(snapshotId, "Snapshot ID");

        var saved = await db.Snapshots
            .AsNoTracking()
            .Where(s => s.Id == snapshotId)
            .Select(s => new
            {
                s.Id,
                s.FromUtc,
                s.ToUtc,
                s.PublishedAtUtc,
                Routes = s.Routes
                    .OrderBy(r => r.Id)
                    .Select(r => new RouteOverviewDto(
                        r.Id,
                        r.Name,
                        s.Trips.Count(t =>
                            t.RouteId == r.Id &&
                            t.Status == "Scheduled" &&
                            t.DepartureUtc >= s.FromUtc &&
                            t.DepartureUtc < s.ToUtc),
                        s.Trips
                            .Where(t =>
                                t.RouteId == r.Id &&
                                t.Status == "Scheduled" &&
                                t.DepartureUtc >= s.FromUtc &&
                                t.DepartureUtc < s.ToUtc)
                            .Min(t => (DateTime?)t.DepartureUtc)))
                    .ToList()
            })
            .SingleOrDefaultAsync(ct);

        return saved is null
            ? throw new SnapshotNotFoundException(snapshotId)
            : new PublishedSnapshot(saved.Id, new TimeWindow(saved.FromUtc, saved.ToUtc),
                saved.PublishedAtUtc, saved.Routes);
    }
}
