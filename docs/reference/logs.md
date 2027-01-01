---
id: 9893bb28-e058-4d9b-aecc-123a6bf246b6
type: semantic
created: '2026-12-29T13:22:31Z'
modified: '2027-01-01T06:10:00Z'
namespace: reference/mcp-server
diataxis_type: reference
title: "Logs"
description: "The fields of the log and the audit log."
tags:
  - reference
  - mcp
  - logs
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
  - type: relates-to
    target: /reference/errors.md
  - type: relates-to
    target: /reference/mounts.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "Logs"
  entity_type: reference-document
---

# Logs

The server records what happens as JSON, with one object on each line.

[Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md#logs-do-not-leak) holds the reasons for what is
recorded and what is left out.

## The log

The log goes to standard error, or to the file that `--log-file` names. It holds no arguments, results, or
credentials, and no events from libraries.

The file can hold empty lines: one after a write that failed, and one for each start if the program may
write to the file but not read it. An empty line stands for no event.

If the reader is slow, such as a client that does not read standard error, up to 1,000 lines wait for it. The
ones after that are lost, and the server goes on.

### Fields of the log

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
<!-- only: content-oci -->
| `domain`, `digest` | The domain of a mount, and the digest of the manifest of its artifact |
| `prompts`, `resources`, `skills` | How many files of that kind a mount holds |
<!-- end: content-oci -->

### Events of the log

An event appears only if the feature that it belongs to is built in. No event has the level `debug` at present.

| Event | Level | When |
|---|---|---|
| `server_started`, `server_stopped` | `info`, or `error` after a problem | The program has read its options and starts its transport, and stops. A server on the network takes connections only from `http_listening` on. If a problem stopped it, even before it served, the `outcome` is `error`. The [problem](errors.md) itself is on standard error, and only there if the command line cannot be read (`usage-invalid`) or the log file cannot be used |
| `http_listening` | `info` | The server takes connections on `port` |
| `http_refused` | `info` | A request over HTTP got an error `status`, such as 403 for a `Host` or `Origin` that is not allowed, or 404 for a method or path that does not exist. If it reached the server, it also has a `request_finished` |
| `content_skipped` | `warn` | The server started without some of the content. `count` says how many problems it passed over |
<!-- only: content-oci -->
| `mount_loaded` | `info` | The server serves the artifact of a mount. The event has the `domain`, the `digest`, and the counts `prompts`, `resources`, and `skills`. It holds no path and no content. With `--skip-bad-content`, the `content_skipped` of all mounts has the `subject` `mounts` |
<!-- end: content-oci -->
| `request_finished` | `info` | A request was answered |
| `request_refused` | `info` | An older client sent `initialize` or `ping`, which this version of the protocol does not have |
| `tool_finished` | `info` | A tool call was answered. `refused` means that the tool did not run, that the client cannot show its question, or that the tool ran and its task was not started. `input_required` means that it asked the user first, and `task` that the work goes on as a task |
| `task_finished` | `info` | The work of a task ended, or the server stopped it. `request` is the number of the call that started it |
| `calls_unfinished` | `warn` | Calls still ran when the time to finish was over: ten minutes after the input ended, or 20 seconds after a server on the network was told to stop. The server stops them within a few seconds |
| `audit_failed` | `error` | The second record of a change could not be written |
| `panic` | `error` | Code failed. The fields `file` and `line` say where. Its message is left out |

<!-- only: auth -->
With authorization on, there are also these:

| Event | Level | When |
|---|---|---|
| `token_refused` | `info` | A caller's token does not count. `subject` says why: `form`, `issuer`, `audience`, `signature`, `time`, `caller`, `scope`, or `unreachable` |
| `keys_loaded` | `info` | The server read the keys of an issuer. `count` says how many it can use |
| `keys_unavailable` | `warn` | The keys of an issuer cannot be read. The event comes each time that the server asks and fails, also when it has no keys from before. Keys from before count for a day |
<!-- end: auth -->

<!-- only: events-webhook -->
With webhooks, there are also these. `subject` is the name of the event:

| Event | Level | When |
|---|---|---|
| `webhook_started` | `info` | A new subscription gets events from now on. Its address has agreed, or is on a host that you trust |
| `webhook_ended` | `info` | A subscription is over. `ok` means that the client ended it, `timed_out` that it was not renewed, `refused` that the caller lost access, `panicked` that the code of the event failed, and `aborted` that the server stopped |
| `webhook_given_up` | `warn` | An event did not arrive in five attempts |
<!-- end: events-webhook -->

<!-- only: telemetry -->
With traces or metrics on, there are also these:

| Event | Level | When |
|---|---|---|
| `metrics_listening` | `info` | The server answers at `/metrics` on `port` |
| `traces_lost` | `warn` | The collector did not take some traces. The server goes on |
<!-- end: telemetry -->

<!-- only: tools -->
## The audit log

The audit log goes to the file that `--audit-file` names. It holds the names of callers, which can be personal data, and
what each call changes, which the author of the tool words from its arguments.

Every change that a tool may make has two records. The first is on disk before
the change is made. If it cannot be written, the call is refused, and an `ended` record with the outcome `refused` is
written before the next record. Calls that are refused while that record waits have none, and neither do calls that are
refused earlier, for wrong arguments or because the server is busy: the log shows them as `refused`.

The path can also lead to a pipe or a device. The server then does not make sure that the records are kept. If it is a
pipe, the server waits at the start until a program reads it.

### Fields of the audit log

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

<!-- only: content-oci -->
For the tools `mount_artifact` and `unmount_artifact`, the `target` is the domain and the digest of the
artifact, and never the source. [Mounts](mounts.md#mounting-at-run-time) gives its form.
<!-- end: content-oci -->

### Special cases

If the first record takes longer than the time limit of the tool, nothing is changed: the log says `timed_out`, and
the audit log says `refused`.

An `ended` record comes when the work really ends. A tool that cannot be stopped can answer
`timed_out` first and get its record later. If the program is killed, the disk fails, or a
tool still blocks a second after the time to finish is over, a `started` record can have no `ended`
record, and the outcome is unknown. After a disk failure, a record
can also appear twice, or a line can hold half a record. The copy and the half line stand for no further change.

This file can hold empty lines for the same reasons as the log.
<!-- end: tools -->
