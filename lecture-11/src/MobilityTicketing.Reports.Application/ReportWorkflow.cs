using System.Security.Cryptography;

namespace MobilityTicketing.Reports.Application;

public sealed class ReportWorkflow(
    IReportObjectStore storage, IReportCatalogue catalogue, IUploadReceipts receipts, ExportLocation destination)
{
    public async Task<string> StageAsync(string reportId, byte[] bytes)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(reportId);
        ArgumentNullException.ThrowIfNull(bytes);

        receipts.Reserve(reportId);

        return await storage.UploadAsync(destination, bytes);
    }

    public async Task<string> PublishAsync(
        string reportId,
        byte[] bytes,
        string? supersedes)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(reportId);
        ArgumentNullException.ThrowIfNull(bytes);

        var versionId = await StageAsync(reportId, bytes);

        var input = new ReportInput(
            reportId,
            destination.Bucket,
            destination.Key,
            versionId,
            Convert.ToHexString(SHA256.HashData(bytes)).ToLowerInvariant(),
            CountRows(bytes));

        await receipts.WriteAsync(input);
        await catalogue.SaveAsync(input, supersedes);

        return versionId;
    }

    public async Task<string> RecoverAsync(
        string reportId,
        string? supersedes)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(reportId);

        var input = await receipts.ReadAsync(reportId);

        if (!string.Equals(input.ReportId, reportId, StringComparison.Ordinal))
            throw new InvalidOperationException(
                "The receipt belongs to a different report.");

        var verification = await CheckAsync(input);

        if (verification != Verification.Matches)
            throw new InvalidOperationException(
                $"Cannot recover report. Verification result: {verification}.");

        await catalogue.SaveAsync(input, supersedes);

        return input.VersionId;
    }

    public async Task<Verification> VerifyAsync(string reportId)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(reportId);

        ReportInput? input;

        try
        {
            input = await catalogue.FindAsync(reportId);
        }
        catch (CatalogueException)
        {
            return Verification.CatalogueReadFailed;
        }

        if (input is null)
            return Verification.UnknownReport;

        return await CheckAsync(input);
    }

    private async Task<Verification> CheckAsync(ReportInput input)
    {
        byte[] bytes;

        try
        {
            bytes = await storage.ReadVersionAsync(
                new ExportLocation(input.Bucket, input.Key),
                input.VersionId);
        }
        catch (ObjectStoreException)
        {
            return Verification.ReadFailed;
        }

        var actualHash = Convert.ToHexString(
            SHA256.HashData(bytes)).ToLowerInvariant();

        var actualRowCount = CountRows(bytes);

        return string.Equals(
                   actualHash,
                   input.Sha256,
                   StringComparison.OrdinalIgnoreCase)
               && actualRowCount == input.RowCount
            ? Verification.Matches
            : Verification.Mismatch;
    }

    private static int CountRows(byte[] bytes)
    {
        if (bytes.Length == 0)
            return 0;

        var count = bytes.Count(value => value == (byte)'\n');

        if (bytes[^1] != (byte)'\n')
            count++;

        return count;
    }
}
