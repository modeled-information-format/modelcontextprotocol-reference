---
diataxis_type: reference
---

# Logs

The logs hold no arguments, results, or credentials.

## The log

One JSON object on each line, on standard error or in the file that `--log-file` names. Events from
libraries are left out, because some hold whole requests.

The file can hold empty lines: one after a write that failed, and one for each start if the program may
write to the file but not read it. Leave them out when you read the file.

If the reader is slow, such as a client that does not read standard error, up to 1,000 lines wait for it. The
ones after that are lost, and the server goes on.

| Field | Meaning |
|---|---|
| `at` | The time, in UTC |
| `level` | `error`, `warn`, `info`, or `debug` |
| `event` | What happened. See the next table |
| `request` | The server's own number for the request |
| `method` | The method or transport |
| `subject` | The tool, the kind of content, or the reason |
| `outcome` | `ok`, `error`, `refused`, `panicked`, `timed_out`, `cancelled`, `input_required`, `task`, or `aborted` |
| `duration_ms` | How long it took |
| `count` | How many |
| `status` | The HTTP status |
| `port` | The port that the server listens on |
| `file`, `line` | Where the code failed |

| Event | When |
|---|---|
| `server_started`, `server_stopped` | The program has read its options and starts its transport, and stops. A server on the network takes connections only from `http_listening` on. If a problem stopped it, even before it served, the level and the `outcome` are `error`. The [problem](errors.md) itself is on standard error |
| `http_listening` | The server takes connections on `port` |
| `http_refused` | A request over HTTP got an error `status`, such as 403 for a `Host` or `Origin` that is not allowed, or 404 for a method or path that does not exist. If it reached the server, it also has a `request_finished` |
| `content_skipped` | The server started without some of the content. `count` says how many problems it passed over |
| `request_finished` | A request was answered |
| `request_refused` | An older client sent `initialize` or `ping`, which this version of the protocol does not have |
| `tool_finished` | A tool call was answered. `refused` means that the tool did not run, that the client cannot show its question, or that the tool ran and its task was not started. `input_required` means that it asked the user first, and `task` that the work goes on as a task |
| `task_finished` | The work of a task ended, or the server stopped it. `request` is the number of the call that started it |
| `calls_unfinished` | Calls still ran when the time to finish was over: ten minutes after the input ended, or 20 seconds after a server on the network was told to stop. The server stops them within a few seconds |
| `audit_failed` | The second record of a change could not be written |
| `panic` | Code failed. The fields `file` and `line` say where. Its message is left out |

<!-- only: auth -->
With authorization on, there are also these:

| Event | When |
|---|---|
| `token_refused` | A caller's token does not count. `subject` says why: `form`, `issuer`, `audience`, `signature`, `time`, `caller`, `scope`, or `unreachable` |
| `keys_loaded` | The server read the keys of an issuer. `count` says how many it can use |
| `keys_unavailable` | The keys of an issuer cannot be read. The last ones count for a day |
<!-- end: auth -->

<!-- only: events-webhook -->
With webhooks, there are also these. `subject` is the name of the event:

| Event | When |
|---|---|
| `webhook_started` | A new subscription gets events from now on. Its address has agreed, or is on a host that you trust |
| `webhook_ended` | A subscription is over. `ok` means that the client ended it, `timed_out` that it was not renewed, `refused` that the caller lost access, `panicked` that the code of the event failed, and `aborted` that the server stopped |
| `webhook_given_up` | An event did not arrive in five attempts |
<!-- end: events-webhook -->

<!-- only: telemetry -->
With traces or metrics on, there are also these:

| Event | When |
|---|---|
| `metrics_listening` | The server answers at `/metrics` on `port` |
| `traces_lost` | The collector did not take some traces. The server goes on |
<!-- end: telemetry -->

<!-- only: tools -->
## The audit log

Every call to a tool that writes has two records in the file that `--audit-file` names. The first is on
disk before the change is made. If it cannot be written, the call is refused, and an `ended` record with the
outcome `refused` follows as soon as the file can be written again. Calls that are refused while that record waits
have none: the log shows them as `refused`.

The path can also lead to a pipe or a device, for a platform that collects the records. The server then cannot
make sure that they are kept. Start the program that reads a pipe first, because the server waits for it.

| Field | In | Meaning |
|---|---|---|
| `at` | Both | The time, in UTC |
| `run` | Both | The same for all records of one run of the program |
| `request` | Both | The number of the request, which is also in the log |
| `record` | Both | `started` or `ended` |
| `action` | Both | The tool |
| `client`, `client_verified` | `started` | Who asked, and whether a token proved it |
| `target` | `started` | What the call changes, as the tool's author worded it |
| `outcome` | `ended` | As in the log, with the exception below |

If the first record takes longer than the time limit of the tool, nothing is changed: the log says `timed_out`, and
the audit log says `refused`.

An `ended` record comes when the work really ends. A tool that cannot be stopped can answer
`timed_out` first and get its record later. If the program is killed, the disk fails, or a
tool still blocks a second after the program was told to stop, a `started` record can have no `ended`
record: treat the outcome as unknown. After a disk failure, a record
can also appear twice, or a line can hold half a record. Ignore the copy and the half line.

This file can hold empty lines for the same reasons as the log.
<!-- end: tools -->
