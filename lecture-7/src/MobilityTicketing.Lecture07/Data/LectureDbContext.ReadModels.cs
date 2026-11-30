using Microsoft.EntityFrameworkCore;

namespace MobilityTicketing.Lecture07.Data;

public partial class LectureDbContext
{
    public DbSet<Snapshot> Snapshots => Set<Snapshot>();

    partial void ConfigureReadModels(ModelBuilder b)
    {
        b.Entity<Snapshot>(e =>
        {
            e.ToTable("snapshots");
            e.HasKey(x => x.Id);
            e.Property(x => x.Id).HasColumnName("id");
            e.Property(x => x.FromUtc).HasColumnName("from_utc");
            e.Property(x => x.ToUtc).HasColumnName("to_utc");
            e.Property(x => x.PublishedAtUtc).HasColumnName("published_at_utc");
            e.HasMany(x => x.Routes).WithOne().HasForeignKey(x => x.SnapshotId);
            e.HasMany(x => x.Trips).WithOne().HasForeignKey(x => x.SnapshotId);
        });

        b.Entity<SnapshotRoute>(e =>
        {
            e.ToTable("snapshot_routes");
            e.HasKey(x => new { x.SnapshotId, x.Id });
            e.Property(x => x.SnapshotId).HasColumnName("snapshot_id");
            e.Property(x => x.Id).HasColumnName("id");
            e.Property(x => x.Name).HasColumnName("short_name");
        });

        b.Entity<SnapshotTrip>(e =>
        {
            e.ToTable("snapshot_trips");
            e.HasKey(x => new { x.SnapshotId, x.Id });
            e.Property(x => x.SnapshotId).HasColumnName("snapshot_id");
            e.Property(x => x.Id).HasColumnName("id");
            e.Property(x => x.RouteId).HasColumnName("route_id");
            e.Property(x => x.DepartureUtc).HasColumnName("scheduled_departure_utc");
            e.Property(x => x.Status).HasColumnName("status");
        });
    }
}
