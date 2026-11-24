using System.Security.Cryptography;

namespace MobilityTicketing.Reports.Application;

public sealed class ReportWorkflow(
    IReportObjectStore storage, IReportCatalogue catalogue, IUploadReceipts receipts, ExportLocation destination)
{
    public async Task<string> StageAsync(string reportId, byte[] bytes)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(reportId);
        ArgumentNullException.ThrowIfNull(bytes);

        var sha256 = Convert.ToHexString(SHA256.HashData(bytes)).ToLowerInvariant();
        var rowCount = CountNewlines(bytes);

        receipts.Reserve(reportId);

        var versionId = await storage.UploadAsync(destination, bytes);

        if (string.IsNullOrWhiteSpace(versionId) || versionId is "null" or "None")
            throw new InvalidOperationException("InvalidVersionId");

        await receipts.WriteAsync(new ReportInput(
            reportId, destination.Bucket, destination.Key, versionId, sha256, rowCount));

        return versionId;
    }

    public async Task<string> PublishAsync(
        string reportId,
        byte[] bytes,
        string? supersedes)
    {
        await StageAsync(reportId, bytes);

        return await RecoverAsync(reportId, supersedes);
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

        var actualRowCount = CountNewlines(bytes);

        return string.Equals(
                   actualHash,
                   input.Sha256,
                   StringComparison.OrdinalIgnoreCase)
               && actualRowCount == input.RowCount
            ? Verification.Matches
            : Verification.Mismatch;
    }

    private static int CountNewlines(byte[] bytes) =>
        bytes.Count(value => value == (byte)'\n');
}
