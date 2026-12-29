---
diataxis_type: reference
---

# Logs

The logs hold no arguments, results, or credentials.

## The log

One JSON object on each line, on standard error or in the file that `--log-file` names. Events from
libraries are left out, because some hold whole requests.

If the program may write to its log or audit file but not read it, each start adds an empty line. Leave
empty lines out when you read the file.

| Field | Meaning |
|---|---|
| `at` | The time, in UTC |
| `level` | `error`, `warn`, `info`, or `debug` |
| `event` | What happened. See the next table |
| `request` | The server's own number for the request |
| `method` | The method or transport |
| `subject` | The tool |
| `outcome` | `ok`, `error`, `refused`, `panicked`, `timed_out`, `cancelled`, or `aborted` |
| `duration_ms` | How long it took |
| `file`, `line` | Where the code failed |

| Event | When |
|---|---|
| `server_started`, `server_stopped` | The program starts to serve, and stops |
| `request_finished` | A request was answered |
| `request_refused` | An older client sent `initialize` or `ping`, which this version of the protocol does not have |
| `tool_finished` | A tool call was answered. `refused` means that the tool did not run |
| `calls_unfinished` | The input ended, and calls still ran ten minutes later. The server stops them a few seconds after this |
| `audit_failed` | The second record of a change could not be written |
| `panic` | Code failed. The fields `file` and `line` say where. Its message is left out |

<!-- only: tools -->
## The audit log

Every call to a tool that writes has two records in the file that `--audit-file` names. The first is on
disk before the change is made. If it cannot be written, the call is refused.

| Field | In | Meaning |
|---|---|---|
| `at` | Both | The time, in UTC |
| `run` | Both | The same for all records of one run of the program |
| `request` | Both | The number of the request, which is also in the log |
| `record` | Both | `started` or `ended` |
| `action` | Both | The tool |
| `client`, `client_verified` | `started` | Who asked, and whether a token proved it |
| `target` | `started` | What the call changes, as the tool's author worded it |
| `outcome` | `ended` | As in the log |

An `ended` record comes when the work really ends. A tool that cannot be stopped can answer
`timed_out` first and get its record later. If the program is killed or the disk fails, a
`started` record can have no `ended` record: treat the outcome as unknown. After a disk failure, a record
can also appear twice, or a line can hold half a record. Ignore the copy and the half line.
<!-- end: tools -->
