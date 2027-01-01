---
id: f980a232-9abb-432f-8638-21309c7cbe38
type: semantic
created: '2026-12-29T13:22:31Z'
modified: '2027-01-01T06:10:00Z'
namespace: reference/mcp-server
diataxis_type: reference
title: "Command line"
description: "Options, defaults, and exit codes."
tags:
  - reference
  - mcp
  - command-line
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
  - type: relates-to
    target: /how-to/serve-over-http.md
  - type: relates-to
    target: /how-to/publish-a-card.md
  - type: relates-to
    target: /how-to/check-callers.md
  - type: relates-to
    target: /how-to/let-programs-in.md
  - type: relates-to
    target: /how-to/let-a-company-decide.md
  - type: relates-to
    target: /how-to/watch-the-server.md
  - type: relates-to
    target: /reference/mounts.md
  - type: relates-to
    target: /how-to/add-a-tool.md
  - type: relates-to
    target: /how-to/mount-content.md
  - type: relates-to
    target: /how-to/ask-the-user.md
  - type: relates-to
    target: /how-to/publish-events.md
  - type: relates-to
    target: /how-to/send-events-to-webhooks.md
  - type: relates-to
    target: /how-to/run-long-work.md
  - type: relates-to
    target: /reference/errors.md
  - type: relates-to
    target: /reference/server-card.md
  - type: relates-to
    target: /reference/http.md
  - type: relates-to
    target: /reference/authorization.md
  - type: relates-to
    target: /reference/telemetry.md
  - type: relates-to
    target: /reference/tools.md
  - type: relates-to
    target: /reference/tasks.md
  - type: relates-to
    target: /reference/events.md
  - type: relates-to
    target: /reference/webhooks.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "Command line"
  entity_type: reference-document
---

# Command line

The command `mcpref` starts the server with one transport.

```text
mcpref TRANSPORT [OPTIONS]
mcpref TRANSPORT --help
mcpref --help
mcpref --version
```

[Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md) holds the reasons for the most
important refusals and limits.

## Transports

<!-- only: stdio -->
`stdio` serves one client over standard input and output, and stops when the input ends or the program
gets an interrupt or terminate signal. Calls that are running when the input ends are finished first,
if that takes at most ten minutes. After a signal, they have about two seconds, and are then stopped.
<!-- end: stdio -->

<!-- only: http -->
`http` serves many clients at `/mcp`, until the program gets an interrupt or terminate signal. It then takes
no more requests, and gives those that run 20 seconds to finish. A client that takes more than 30 seconds to
send the headers of a request, or the next part of its body, is dropped. A request may have at most 4 MiB.
<!-- end: http -->

## Options

An option whose default is "Off" takes no value. An option that "can be repeated" adds one more value each time.

### Log and help

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--log-level LEVEL` | `info` | `off`, `error`, `warn`, `info`, or `debug` | The least serious events to log |
| `--log-file PATH` | Standard error | None | Add the log to this file |
| `--help` | Off | None | List the options of a transport. Without a transport, list the transports |
| `--version` | Off | Without a transport | Print the version |

<!-- only: http -->
### HTTP

These options are for `http`. Guide: [Serve clients over HTTP](../how-to/serve-over-http.md).
Reference: [HTTP](http.md).

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--listen ADDRESS` | `127.0.0.1:8080` | An IP address of this computer, and a port | Where the server listens. Port 0 stands for any free one, which the log names |
| `--public-url URL` | None | `https`, except on this computer | The address that clients use, such as `https://mcp.example.com/mcp`. Its host is allowed. `https` says that a proxy uses HTTPS |
| `--allow-host HOST` | None | Can be repeated | Another host that clients may ask for. Without a port, every port is allowed. `localhost`, `127.0.0.1`, `[::1]`, and a local address that `--listen` names are always allowed |
| `--allow-origin ORIGIN` | None | Can be repeated | A web page that may use the server. Without a port, it is the usual one, 443 or 80 |
| `--allow-no-authorization` | Off | None | Accept that anyone who reaches the server can use it |
| `--allow-plain-http` | Off | None | Accept that requests cross the network without encryption |

The last two are needed only when other computers can reach the server: it listens on an address that is not
local, or accepts a host that is not.
<!-- end: http -->

<!-- only: server-card -->
With the feature `server-card`, `http` needs `--public-url`. It then also serves the card at `/mcp/server-card`
and the AI Catalog at `/.well-known/ai-catalog.json`. [Server card](server-card.md) shows both. Guide:
[Tell clients about the server](../how-to/publish-a-card.md).
<!-- end: server-card -->

<!-- only: auth -->
### Authorization

These options are for `http` too. Guide: [Check who calls](../how-to/check-callers.md).
Reference: [Authorization](authorization.md).

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--issuer URL` | None | An `https` address with a host, or an `http` address of this computer. No `?`, `#`, or `@`. Needs `--public-url`. Can be repeated | Let in only callers with a token from this authorization server |
| `--audience TEXT` | The public address | Needs `--issuer` | The name of this server in tokens |
| `--scope SCOPE` | None | Needs `--issuer`. Not empty. Only visible ASCII characters, so no space. No `"` and no `\` | The scope that every request needs |
| `--write-scope SCOPE` | `mcp:write` | Needs `--issuer` | The scope that a tool needs unless it is marked as only reading. It includes the other one |
| `--client-credentials` | Off | Needs `--issuer` | List OAuth Client Credentials in `server/discover`. Guide: [Let a program in](../how-to/let-programs-in.md) |
| `--enterprise-managed` | Off | Needs `--issuer` | List Enterprise-Managed Authorization in `server/discover`. Guide: [Let a company decide](../how-to/let-a-company-decide.md) |

With `--issuer`, `--allow-no-authorization` is not needed, and has no effect.

<!-- only: tasks -->
A reply to a question of a task needs the scope that the task's tool needs.
<!-- end: tasks -->
<!-- end: auth -->

<!-- only: telemetry -->
### Traces and metrics

Guide: [Watch the server](../how-to/watch-the-server.md).
Reference: [Traces and metrics](telemetry.md).

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--trace-export URL` | None | The whole address, with its path | Send a trace of each request to this OpenTelemetry collector, such as `http://127.0.0.1:4318/v1/traces` |
| `--metrics ADDRESS` | None | An IP address of this computer, and a port | Serve metrics at `/metrics` on this address, such as `127.0.0.1:9464`. Port 0 stands for any free one, which the log names |
| `--allow-open-metrics` | Off | Needs `--metrics` | Accept that other computers can read the metrics |
<!-- end: telemetry -->

<!-- only: https -->
### Requests to other systems

This option is for every request that the server itself makes to another system.

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--ca-file PATH` | None | A PEM file with certificates and nothing else | Also trust the certificate authorities in this file |
<!-- end: https -->

<!-- only: tools -->
### Tools

Guide: [Add a tool](../how-to/add-a-tool.md).
Reference: [Tools](tools.md).

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--allow-writes` | Off | Needs `--audit-file` | Turn on the tools that change something |
| `--audit-file PATH` | None | Needs `--allow-writes` | Add a record of every change to this file. A new file can be read only by the user that runs the program |
| `--max-result-characters NUMBER` | 25000 | At least 1 | The longest result or error of a tool that only reads, and the longest error when a call is refused. A longer one is refused, never shortened. An error of under about 70 characters is always kept |
| `--max-calls NUMBER` | 32 | From 1 to 256 | How many tool calls may run at once. The next one is told to try again |

<!-- only: input -->
A result for which the user answered a question is never refused for its length.
<!-- end: input -->
<!-- end: tools -->

<!-- only: content -->
### Content

Guide: [Mount content](../how-to/mount-content.md).

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--content FOLDER` | None | None | Serve the files in this folder. They are read once, when the server starts |
| `--skip-bad-content` | Off | Needs `--content` | Start without the files that cannot be served, instead of stopping |
<!-- only: content-oci -->

With mounts, `--skip-bad-content` needs `--content`, `--mount`, or `--mounts`. It also passes over the content of
a mount that cannot be served. It does not excuse a wrong mount, manifest, or digest.

### Mounts

[Mounts](mounts.md) has the keys of a mount, the rules of each option, and the variables.

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--mount MOUNT` | None | `KEY=VALUE` pairs with commas. Give it once for each mount | Serve an OCI artifact, pinned by its digest, under a domain |
| `--mounts FILE` | None | A TOML file | Read mounts from this file too |
| `--max-mounts COUNT` | 16 | None | How many artifacts the server loads |
| `--max-mount-files COUNT` | 10000 | None | How many files one artifact may hold |
| `--max-mount-bytes BYTES` | 67108864 | None | How many bytes one artifact may hold, unpacked |
| `--allow-runtime-mounts` | Off | Needs `--runtime-source` and `--allow-writes`. With `http`, also `--single-instance` and `--issuer` | Offer the tools `mount_artifact` and `unmount_artifact` |
| `--single-instance` | Off | None | State that one copy of the program serves the clients |
| `--runtime-source PREFIX` | None | Needs `--allow-runtime-mounts`. Give it once for each source | A folder of layouts that a client may mount from. With `content-oci-fetch`, also a registry with a repository |
| `--runtime-key FILE` | None | Needs `--allow-runtime-mounts` | Require a signature under this public key on every artifact that a client mounts |
<!-- only: content-oci-fetch -->
| `--mount-registry HOST` | None | Give it once for each registry | Allow a fetch from this registry |
| `--mount-scratch FOLDER` | The folder for temporary files of the system | No colon in the path | Where the folder of each fetch is made |
| `--mount-auth-file FILE` | None | None | The file of registry credentials that skopeo reads |
| `--mount-policy FILE` | The policy of the system | Not used for a mount with a `key` | The signature policy that skopeo applies to a mount without a `key` |
| `--mount-registries-d FOLDER` | The folder of the system. For a mount with a `key`, a folder that the server writes | None | The folder that tells skopeo where signatures are |
| `--mount-fetch-seconds SECONDS` | 300 | None | Stop a fetch that takes longer |
<!-- end: content-oci-fetch -->
<!-- end: content-oci -->
<!-- end: content -->

<!-- only: input -->
### Questions to the user

Guide: [Ask the user](../how-to/ask-the-user.md).

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--state-key-file PATH` | A new key at each start. None with `http` | `http` needs it. At least 32 bytes | The file with the key that signs what a client keeps while the user answers |
<!-- end: input -->

<!-- only: events -->
### Events

Guide: [Tell clients about events](../how-to/publish-events.md).
Reference: [Events](events.md).

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--max-event-streams NUMBER` | 64 | From 1 to 1024 | How many streams of events may be open at once. One caller with a token may have a quarter of them. The next one is told to try again. Polls have no such limit |
<!-- end: events -->

<!-- only: events-webhook -->
### Webhooks

These options have no effect without `--issuer`. Guide:
[Send events to webhooks](../how-to/send-events-to-webhooks.md).
Reference: [Webhooks](webhooks.md).

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--max-webhooks NUMBER` | 1000 | From 1 to 10000 | How many webhook subscriptions there may be. One caller can have a tenth of them, rounded up |
| `--trust-webhook-host URL` | None | Can be repeated | Send events to every address on this host and port without asking it first, such as `https://hooks.example.com`. The port is 443 unless given |

These limits are fixed:

| What | For one caller | For one caller on one host | For one host |
|---|---|---|---|
| Deliveries on their way at once | 8 | None | None |
| First messages to a new address on their way at once | 4 | None | None |
| First messages to a new address in a minute | 30 | 10 | 60 |

A trusted host gets no first message, so the last two do not count there.

These limits are fixed too:

| What | Limit |
|---|---|
| Requests of all callers on their way at once | 64 |
| Wait of a new subscription for a free place | 10 seconds. It is then refused |
| Messages of one subscription that are on their way, or wait for their next attempt | 8 |
<!-- end: events-webhook -->

<!-- only: tasks -->
### Tasks

Guide: [Run long work as a task](../how-to/run-long-work.md).
Reference: [Tasks](tasks.md).

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--max-tasks NUMBER` | 32 | From 1 to 128 | How many tasks may run at once. One caller with a token may have half of them, rounded up, and may keep 100 with those that have ended. A call that would start another one is told to try again |
| `--max-task-seconds SECONDS` | 3600 | From 1 to 604800, which is a week | The longest that a task may take, whatever its tool allows |
<!-- end: tasks -->

<!-- only: https -->
## Environment variables

If the environment names a proxy, such as in `HTTPS_PROXY`, the server's requests to other systems use it. Those to
this computer never do.
<!-- only: events-webhook -->
Those to webhooks never use a proxy.
<!-- end: events-webhook -->

<!-- only: telemetry -->
`OTEL_EXPORTER_OTLP_HEADERS` and `OTEL_EXPORTER_OTLP_TRACES_HEADERS` hold headers for the collector. With either one,
the address in `--trace-export` has to be `https`, except on this computer.
<!-- end: telemetry -->
<!-- end: https -->

## Exit codes

| Code | Meaning |
|---|---|
| 0 | The client left, the system asked the program to stop, or it printed its help or version |
| 2 | An option is wrong or missing |
| 4 | A file cannot be used |
| 5 | The connection failed, or the address cannot be used |
| 70 | A mistake in the program |

[Errors](errors.md) describes each problem that stops the program.
