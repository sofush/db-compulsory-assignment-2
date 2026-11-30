namespace MobilityTicketing.Lecture07.Data;

public static class ClockTime
{
    public static DateTime UtcNow(TimeProvider clock)
    {
        var ticks = clock.GetUtcNow().UtcDateTime.Ticks;
        return new(ticks - ticks % TimeSpan.TicksPerMicrosecond, DateTimeKind.Utc);
    }
}
