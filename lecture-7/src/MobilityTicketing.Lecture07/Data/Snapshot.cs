namespace MobilityTicketing.Lecture07.Data;

public class Snapshot
{
    public string Id { get; set; } = "";
    public DateTime FromUtc { get; set; }
    public DateTime ToUtc { get; set; }
    public DateTime PublishedAtUtc { get; set; }
    public virtual ICollection<SnapshotRoute> Routes { get; set; } = new List<SnapshotRoute>();
    public virtual ICollection<SnapshotTrip> Trips { get; set; } = new List<SnapshotTrip>();
}

public class SnapshotRoute
{
    public string SnapshotId { get; set; } = "";
    public string Id { get; set; } = "";
    public string Name { get; set; } = "";
}

public class SnapshotTrip
{
    public string SnapshotId { get; set; } = "";
    public string Id { get; set; } = "";
    public string RouteId { get; set; } = "";
    public DateTime DepartureUtc { get; set; }
    public string Status { get; set; } = "";
}
