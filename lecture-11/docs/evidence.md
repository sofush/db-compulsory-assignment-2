# Trace the project boundaries

S3:
Program.cs -> ReportWorkflow.cs -> IReportObjectStore -> S3ReportObjectStore

SQL:
Program.cs -> ReportWorkflow.cs -> IReportCatalogue -> ReportCatalogue

# Cloud Storage: evidence

Recovery

```bash
$ report recover R-002 R-001
Cannot recover report. Verification result: Mismatch.
```

Viser SHA-256 mismatch.

Recovery with nonexistent predecessor

```bash
$ report recover R-002 DOES-NOT-EXIST
ReportConflict
```

Fejler da predecessor ID er ugyldig.

```bash
$ report recover R-002 R-001
b807de1d-2491-41ad-a1d8-d7b1cd6bd9da
```

```bash
$ report verify R-001
Matches

$ report verify R-002
Matches
```

```bash
$ lab_compose down object-store
[+] down 2/2
 ✔ Container mobility-storage-lab-object-store-1 Removed
 ! Network mobility-storage-lab_default          Resource is still in use

$ report verify R-001
ReadFailed
```

| Scenario | Prediction | Command, result and exit status | What changed in the catalogue and bucket? |
| --- | --- | --- | --- |
| Publish the original | | | |
| Interrupt after staging a correction | | | |
| Recover with a mismatched receipt | | | |
| Recover with a nonexistent predecessor | | | |
| Recover and repeat recovery | | | |
| Verify the original after the correction | | | |
| Verify with object storage stopped | | | |

## Version IDs and row counts

## An additional check

## Storage decision
