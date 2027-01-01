---
id: d79d1ee2-9e4d-4358-9a54-a366710c7054
type: procedural
created: '2026-12-29T17:28:46Z'
modified: '2027-01-01T06:10:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to watch the server"
description: "Send traces, and serve metrics."
tags:
  - how-to
  - mcp
  - watch-the-server
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /reference/telemetry.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to watch the server"
  entity_type: how-to-guide
---

# How to watch the server

Do this when you want to see how the server is used, how long requests take, and which ones fail. The server can send a
trace of each request, and serve metrics. Both are off until you turn them on, and the [log](../reference/logs.md) works
without them.

Neither holds arguments, results, content, or names of people. Both hold the names of methods, tools, and events, how each
ended, and times. Metrics also hold the HTTP status, and the `subject` of events in the log. Traces also hold the name and version
of the server, and the number of the client's own trace.
[Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md#logs-do-not-leak) says why.

## Prerequisites

- The program `mcpref`, built with the feature `telemetry`. `cargo build --release`, with `--features` and a list if the
  feature is not on by default, puts it at `target/release/mcpref`
- For traces, a collector that takes OpenTelemetry traces over HTTP
- For metrics, `curl`, and Prometheus or another program that reads its format

In the commands, `TRANSPORT` is `stdio` or `http`, with the options that you use.

## Send traces

1. Run the collector. Most use port 4318.
2. If the collector needs a password or a key, put it in the variable `OTEL_EXPORTER_OTLP_HEADERS`, such as
   `authorization=Bearer%20KEY`. The address in the next step then has to be `https`, except on this computer.
3. Start the server with the whole address, path included. If a private authority signed the collector's certificate, add
   `--ca-file`:

   ```bash
   mcpref TRANSPORT --trace-export http://127.0.0.1:4318/v1/traces
   ```

4. Send a request, and look for the service `mcpref` in the collector. A trace can take about five seconds to
   arrive.

You now see one span for each request. Its name is the method, with the name of the tool after it in a tool call:

| Attribute | Holds |
|---|---|
| `mcp.method.name` | The method, such as `tools/call` |
| `gen_ai.tool.name` | The tool, in a tool call |
| `error.type` | How the request or the tool call failed. Absent if it did not |

To join these traces to those of a client, let the client send a valid `traceparent`.

If traces are missing, look for the event `traces_lost` in the [log](../reference/logs.md). The server goes on when the
collector is away, and those traces are lost.

## Serve metrics

1. Start the server with a free port of this computer. Two servers on one computer need two ports:

   ```bash
   mcpref TRANSPORT --metrics 127.0.0.1:9464
   ```

2. Send a request, and read the metrics. This prints lines that start with `mcpref_`, which is the name of the project
   with `_` for each `-`. The program takes it from `NAME` in `crates/mcpref/src/lib.rs`:

   ```bash
   curl http://127.0.0.1:9464/metrics
   ```

3. Give that address to Prometheus, or to the other program that reads the metrics. Use `localhost` or a local IP
   address. While the address of `--metrics` is local, the server refuses any other host with the status 403. With
   `--allow-open-metrics` and an address that is not local, it answers every host.
4. Set up alerts in that program if you want them. The server sends none.

If the server runs in a container, another container or computer has to reach the port:

1. Use `--metrics 0.0.0.0:9464 --allow-open-metrics`.
2. Let only your monitoring reach the port. The metrics have no password.

These are the metrics:

| Metric | Labels | Holds |
|---|---|---|
| `mcpref_requests_total` | `method`, `outcome` | How many requests were answered |
| `mcpref_request_duration_seconds` | `method` | How long they took |
| `mcpref_tool_calls_total` | `tool`, `outcome` | How many tool calls were answered |
| `mcpref_tool_call_duration_seconds` | `tool` | How long they took |
| `mcpref_tasks_total` | `tool`, `outcome` | How many tasks ended. Only with the feature `tasks` |
| `mcpref_events_total` | `event`, `subject`, `status` | How often each other event of the log happened, whatever `--log-level` says. Without a subject, `subject` is empty, and without an HTTP status, `status` is 0 |

[Command line](../reference/command-line.md) describes the options.
[Traces and metrics](../reference/telemetry.md) lists every metric, label, and attribute of a span.
