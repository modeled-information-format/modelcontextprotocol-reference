---
diataxis_type: how-to
---

# Watch the server

This needs the feature `telemetry`. The server can send a trace of each request, and serve metrics. Both are
off until you turn them on, and the [log](../reference/logs.md) works without them.

Neither holds arguments, results, content, or names of people. They hold the names of methods, tools, and events, how
each ended, and times. Metrics also hold the HTTP status and the `subject` of events in the log. Traces also hold the
name and version of the server, and the number of the client's own trace.

## Send traces

1. Run a collector that takes OpenTelemetry traces over HTTP. Most use port 4318.
2. Start the server with the whole address, path included. Here and below, `TRANSPORT` is `stdio` or `http`, with
   the options that you use. `cargo build --release` puts the program at `target/release/mcpref`:

   ```bash
   mcpref TRANSPORT --trace-export http://127.0.0.1:4318/v1/traces
   ```

3. Send a request, and look for the service `mcpref` in the collector. A trace can take about five seconds to
   arrive.

Each request is one span. Its name is the method, with the name of the tool after it in a tool call:

| Attribute | Holds |
|---|---|
| `mcp.method.name` | The method, such as `tools/call` |
| `gen_ai.tool.name` | The tool, in a tool call |
| `error.type` | How the request or the tool call failed. Absent if it did not |

A trace joins the client's own one when the client sends a valid `traceparent`. The server ignores `tracestate`
and `baggage`, because they can hold any text.

If the collector needs a password or a key, put it in the variable `OTEL_EXPORTER_OTLP_HEADERS`, such as
`authorization=Bearer%20KEY`. The address then has to be `https`, except on this computer. If a private
authority signed the collector's certificate, add `--ca-file`.

When the collector is away, the server goes on and the traces are lost. The log then has the event `traces_lost`.

## Serve metrics

1. Start the server with a free port of this computer:

   ```bash
   mcpref TRANSPORT --metrics 127.0.0.1:9464
   ```

2. Read the metrics:

   ```bash
   curl http://127.0.0.1:9464/metrics
   ```

3. Give that address to Prometheus, or to another program that reads its format.

At a local address, the server answers only requests for `localhost` or a local IP address, and refuses any other host
with the status 403.

Two servers on one computer need two ports. In a container, another container or computer has to reach the port,
so use `--metrics 0.0.0.0:9464 --allow-open-metrics`, and let only your monitoring reach it. The metrics have no
password.

| Metric | Labels | Holds |
|---|---|---|
| `mcpref_requests_total` | `method`, `outcome` | How many requests were answered |
| `mcpref_request_duration_seconds` | `method` | How long they took |
| `mcpref_tool_calls_total` | `tool`, `outcome` | How many tool calls were answered |
| `mcpref_tool_call_duration_seconds` | `tool` | How long they took |
| `mcpref_tasks_total` | `tool`, `outcome` | How many tasks ended. Only with the feature `tasks` |
| `mcpref_events_total` | `event`, `subject`, `status` | How often each other event of the log happened, whatever `--log-level` says. Without a subject, `subject` is empty, and without an HTTP status, `status` is 0 |

The server sends no alerts. The system that reads the metrics decides who hears about what.
