using Microsoft.EntityFrameworkCore;
using MobilityTicketing.Lecture07.Contracts;
using MobilityTicketing.Lecture07.Data;

namespace MobilityTicketing.Lecture07.Commands;

public static class PublishSnapshotCommand
{
    public static Task<PublishResult> ExecuteAsync(string connection, string snapshotId, TimeWindow window,
        TimeProvider clock, ApplicationHooks hooks, CancellationToken ct = default)
    {
        DatabaseSession.RequireText(snapshotId, "Snapshot ID");
        window.Validate();

        return DatabaseSession.WriteAsync(connection, "publish:" + snapshotId, async db =>
        {
            var existing = await db.Snapshots.AsNoTracking()
                .SingleOrDefaultAsync(s => s.Id == snapshotId, ct);

            if (existing is not null)
            {
                if (existing.FromUtc != window.FromUtc || existing.ToUtc != window.ToUtc)
                    throw new SnapshotConflictException(snapshotId);

                return PublishResult.AlreadyPublished;
            }

            var publishedAt = ClockTime.UtcNow(clock);

            await db.Database.ExecuteSqlInterpolatedAsync(
                $"insert into lab07.snapshots (id, from_utc, to_utc, published_at_utc) values ({snapshotId}, {window.FromUtc}, {window.ToUtc}, {publishedAt})", ct);

            await db.Database.ExecuteSqlInterpolatedAsync(
                $"insert into lab07.snapshot_routes (snapshot_id, id, short_name) select {snapshotId}, r.id, r.short_name from lab07.routes r", ct);

            await db.Database.ExecuteSqlInterpolatedAsync(
                $"insert into lab07.snapshot_trips (snapshot_id, id, route_id, scheduled_departure_utc, status) select {snapshotId}, t.id, t.route_id, t.scheduled_departure_utc, t.status from lab07.trips t where t.scheduled_departure_utc >= {window.FromUtc} and t.scheduled_departure_utc < {window.ToUtc}", ct);

            return PublishResult.Published;
        }, ct, hooks.BeforePublishCommit);
    }
}
