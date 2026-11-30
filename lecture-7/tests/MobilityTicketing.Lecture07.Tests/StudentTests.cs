using MobilityTicketing.Lecture07.Contracts;
using MobilityTicketing.Lecture07.Diagnostics;
using Xunit;

namespace MobilityTicketing.Lecture07.Tests;

[Trait("Category", "Student")]
public class StudentTests : Fixture
{
    [Fact]
    public async Task Published_plan_keeps_its_values_after_live_commands_change_the_board()
    {
        await App.PublishSnapshotAsync("morning", TimeWindow.Morning);
        var published = await App.ReadSnapshotAsync("morning");
        await App.CancelTripAsync("T102");
        Assert.Equal(RenameResult.Renamed, await App.RenameRouteAsync("R1", "  City Ring  "));

        AssertRows(Baseline, published.Routes);
        AssertRows([Baseline[0] with { RouteName = "City Ring", ScheduledTripCount = 1, NextDepartureUtc = Utc(6, 20) },
            ..Baseline.Skip(1)], await App.ReadOverviewAsync(TimeWindow.Morning));
        AssertRows(Baseline, (await App.ReadSnapshotAsync("morning")).Routes);
    }

    [Fact]
    public async Task Booking_receipt_is_stable_after_cancellation_and_a_later_clock()
    {
        var first = await App.BookTripAsync("T102", "same-request");
        Assert.Equal(BookingStatus.Booked, first.Status);
        await App.CancelTripAsync("T102");
        Clock.Now = Clock.Now.AddHours(2);

        var retry = await App.BookTripAsync("T102", "same-request");
        Assert.Equal(BookingStatus.AlreadyBooked, retry.Status);
        Assert.Equal(first.Receipt, retry.Receipt);
        Assert.Equal(BookingStatus.RequestConflict, (await App.BookTripAsync("T201", "same-request")).Status);
        Assert.Equal(BookingStatus.Cancelled, (await App.BookTripAsync("T102", "fresh-request")).Status);
    }

    [Fact]
    public async Task Failed_publication_rolls_back_and_leaves_an_earlier_plan_readable()
    {
        await App.PublishSnapshotAsync("kept", TimeWindow.Morning);
        var before = await State();
        var failing = new StudentApplication(Connection, Clock, new ApplicationHooks
        {
            BeforePublishCommit = () => throw new InvalidOperationException("stop before commit")
        });

        await Assert.ThrowsAsync<InvalidOperationException>(
            () => failing.PublishSnapshotAsync("broken", TimeWindow.Morning));
        Assert.Equal(before, await State());
        AssertRows(Baseline, (await App.ReadSnapshotAsync("kept")).Routes);
        await Assert.ThrowsAsync<SnapshotNotFoundException>(() => App.ReadSnapshotAsync("broken"));
    }

    [Fact]
    public async Task Concurrent_plans_keep_their_own_windows_and_rows()
    {
        var later = new TimeWindow(Utc(7, 0), Utc(8, 0));
        var results = await Task.WhenAll(
            App.PublishSnapshotAsync("morning", TimeWindow.Morning),
            App.PublishSnapshotAsync("later", later));

        Assert.All(results, r => Assert.Equal(PublishResult.Published, r));
        AssertRows(Baseline, (await App.ReadSnapshotAsync("morning")).Routes);
        var savedLater = await App.ReadSnapshotAsync("later");
        Assert.Equal(later, savedLater.Window);
        Assert.Equal(1, savedLater.Routes[0].ScheduledTripCount);
        Assert.Equal(Utc(7, 0), savedLater.Routes[0].NextDepartureUtc);
    }

    [Fact]
    public async Task Invalid_inputs_are_rejected_before_any_measured_query_or_write()
    {
        await App.PublishSnapshotAsync("kept", TimeWindow.Morning);
        var before = await State();
        var measurement = new RunMeasurement { Active = true };
        var app = new StudentApplication(Connection, Clock, measurement: measurement);
        var invalid = new TimeWindow(Utc(6, 0).AddTicks(7), Utc(7, 0));

        await Assert.ThrowsAsync<ArgumentException>(() => app.ReadOverviewAsync(invalid));
        await Assert.ThrowsAsync<ArgumentException>(() => app.PublishSnapshotAsync("kept", invalid));
        await Assert.ThrowsAsync<ArgumentException>(() => app.ReadSnapshotAsync(" "));
        Assert.Equal(0, measurement.ExecutedReadCommands);
        Assert.Equal(before, await State());
    }
}
