# Lecture 10 evidence

## Experiments

Use a new ID for each independent trial. Keep the same ID when inspecting or
retrying the same logical request. Save the full JSON beside these notes.

| Member state | Action | Operation ID | Read/write settings | Prediction | Actual result / saved output |
| --- | --- | --- | --- | --- | --- |
| PRIMARY | write | BASE-MAJ | { "w": "majority", "wtimeout": 2000 } | "Requests acknowledgment that the calculated majority of data-bearing voting members have durably written the change to their local oplog.", dvs. 2 | { "outcome": "Acknowledged", "n": 1, "durationMs": 55 } |
| PRIMARY | write | BASE-ONE | { "w": 1, "wtimeout": 2000 } | "Requests acknowledgment that the write operation has propagated to the standalone mongod or the primary in a replica set.", dvs. kun 1 | { "outcome": "Acknowledged", "n": 1, "durationMs": 49 } |
| PRIMARY | read | BASE-MAJ | { "readPreference": "primary", "readConcern": "local" } | Dokumentet burde kunne læses på den primære replica | Dokumentet kan læses: { "outcome": "Present", "durationMs": 67 } |
| SECONDARY | read | BASE-MAJ | { "readPreference": "secondary", "readConcern": "local" } | Dokumentet burde kunne læses på den sekundære replica | Dokumentet kan kun kunne læses, hvis replication er færdig: { "outcome": "Present", "durationMs": 57 } |
| PRIMARY + SECONDARY | write | ACK-ALL | { "w": 3, "wtimeout": 2000 } | Burde timeout, da der kun er 2 replicas kørende | Timeout: "error": { "code": 64, "codeName": "WriteConcernFailed", "message": "waiting for replication timed out" } |
| PRIMARY + SECONDARY | read | ACK-ALL | { "readPreference": "primary", "readConcern": "local" } | Kan muligvis stadig læses, selvom det ikke er alle replicas der har acknowledgment | Kan læses: { "outcome": "Present", "durationMs": 50 }|
| PRIMARY | read | BASE-MAJ | { "readPreference": "primary", "readConcern": "local" } | Burde fejle uden en primær replica | Fejler, med timeout (2s) |
| SECONDARY | read | BASE-MAJ | { "readPreference": "secondary", "readConcern": "local" } | Burde kunne læses fra den sekundære replica | Læser, med timeout (2s): { "outcome": "Present", "durationMs": 50 } |
| PRIMARY | write | NO-MAJ-ONE | { "readPreference": "primary" } | Burde fejle uden en primary | Fejler, med timeout (2s) |
| PRIMARY | write | NO-MAJ-MAJ | { "readPreference": "primary" } | Burde fejle uden en primary | Fejler, med timeout (2s) |
| PRIMARY | write | RECOVERED-01 | { "readPreference": "primary" } | Burde skrive som normalt  | Skriver: { "w": "majority", "wtimeout": 2000 } |

## Read-only verification

| Operation ID | Earlier write outcome | Verification result | What this establishes / leaves uncertain |
| --- | --- | --- | --- |
| BASE-MAJ | Present | PresentMatches | Baseline |
| BASE-ONE | Present | PresentMatches | Nåede at replikere til flertal før skift, men var ikke garanteret ved skrivning. |
| FAILOVER-01 | Present | PresentMatches | Skrivningen nåede flertal. |
| FAILOVER-02 | Present | PresentMatches | Bekræfter at skrivningen overlevede primær-skiftet. |
| ACK-ALL | Present | PresentMatches | Viser at en klientfejl som manglende acknowledgment ikke nødvendigvis betyder at den ikke skriver. |
| NO-MAJ-ONE | UnknownWriteOutcome | AbsentAtVerification | Uden flertal kan en skrivning gå tabt. |
| NO-MAJ-MAJ | UnknownWriteOutcome | AbsentAtVerification | Uden flertal kan en skrivning gå tabt. |
| RECOVERED-01 | Acknowledged | PresentMatches | Kan skrive igen når flertallet er genskabt. |
| NEVER-SENT | (ingen) | AbsentAtVerification | Tester implementeringen af scripts/verify.js |

## Stop the primary

```
$ bash run.sh status mongo2 | jq

{
  "contactedMember": "mongo2",
  "outcome": "StatusRead",
  "members": [
    {
      "name": "mongo1:27017",
      "state": "(not reachable/healthy)",
      "health": 0,
    },
    {
      "name": "mongo2:27017",
      "state": "PRIMARY",
      "health": 1,
    },
    {
      "name": "mongo3:27017",
      "state": "SECONDARY",
      "health": 1,
    }
  ],
  "durationMs": 56
}
```

## Lose the majority

```
$ bash run.sh status mongo2 | jq

{
  "contactedMember": "mongo2",
  "outcome": "StatusRead",
  "members": [
    {
      "name": "mongo1:27017",
      "state": "(not reachable/healthy)",
      "health": 0,
    },
    {
      "name": "mongo2:27017",
      "state": "SECONDARY",
      "health": 1,
    },
    {
      "name": "mongo3:27017",
      "state": "(not reachable/healthy)",
      "health": 0,
    }
  ],
  "durationMs": 47
}
```

## Application policy

| Operation | Freshness/consistency needed | During an outage | What the user sees | After recovery | Reason / evidence |
| --- | --- | --- | --- | --- | --- |
| Journey search | | | | | |
| Ticket purchase | | | | | |
| Reporting | | | | | |

## AI second opinion

- Prompt and model:
- Suggested claim or experiment:
- My prediction:
- Actual output:
- Decision and remaining uncertainty:
