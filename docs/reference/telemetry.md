---
id: f4799113-3d34-46d4-b49b-4fcf8f50200a
type: semantic
created: '2027-01-01T05:21:05Z'
modified: '2027-01-01T05:40:00Z'
namespace: reference/mcp-server
diataxis_type: reference
title: "Traces and metrics"
description: "Every option, metric, span, and attribute of the feature telemetry, and what stops the server."
tags:
  - reference
  - mcp
  - telemetry
  - traces
  - metrics
temporal:
  '@type': TemporalMetadata
  validFrom: '2027-01-01T05:21:05Z'
  recordedAt: '2027-01-01T05:21:05Z'
relationships:
  - type: relates-to
    target: /how-to/watch-the-server.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /reference/errors.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /reference/template-names.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "Traces and metrics"
  entity_type: reference-document
---

# Traces and metrics

The feature `telemetry` sends a trace of each request to an OpenTelemetry collector, and serves metrics in the
format of Prometheus. Each of the two is off until its option turns it on.

Guide: [Watch the server](../how-to/watch-the-server.md).
[Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md#logs-do-not-leak) holds the
reasons for what is left out.

## Synopsis

```text
mcpref TRANSPORT [--trace-export URL] [--metrics ADDRESS [--allow-open-metrics]] [--ca-file PATH]
```

## Options

The options are the same for every transport. None of them has an environment variable of its own.

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--trace-export URL` | None | `http` or `https`, a host, and a path that is more than `/`. No `@` | Send a span for each request to this collector, such as `http://127.0.0.1:4318/v1/traces` |
| `--metrics ADDRESS` | None | An IP address of this computer, and a port. A local address, unless `--allow-open-metrics` is given | Serve the metrics at `/metrics` on this address, such as `127.0.0.1:9464`. Port 0 stands for any free one, which the event `metrics_listening` names |
| `--allow-open-metrics` | Off | Needs `--metrics` | Accept an address that is not local, so that other computers can read the metrics |
| `--ca-file PATH` | None | A PEM file with certificates and nothing else | Also trust these certificate authorities when the server sends to the collector |

[Command line](command-line.md) lists the options of the other features.

## Environment variables

| Variable | Read by | Rules | Meaning |
|---|---|---|---|
| `OTEL_EXPORTER_OTLP_HEADERS` | The exporter of the traces | If it is not empty, the address of `--trace-export` is `https`, or is `http` on this computer | Headers for the collector, which can hold a credential |
| `OTEL_EXPORTER_OTLP_TRACES_HEADERS` | The exporter of the traces | The same | The same. If this variable is set, the exporter does not read `OTEL_EXPORTER_OTLP_HEADERS` |
| `OTEL_BSP_SCHEDULE_DELAY` | The sender of the batches | A whole number of milliseconds | How long the sender waits between two batches. 5000 without the variable |
| `OTEL_BSP_MAX_EXPORT_BATCH_SIZE` | The sender of the batches | A whole number. A number above the one of `OTEL_BSP_MAX_QUEUE_SIZE` counts as that one | The most spans in one batch. 512 without the variable |
| `OTEL_BSP_MAX_QUEUE_SIZE` | The sender of the batches | A whole number | The most spans that wait to be sent. 2048 without the variable |
| `HTTPS_PROXY` and the other variables that name a proxy | The client that sends the traces | Not used for a collector on this computer | The proxy for the requests to the collector |

`OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` turn nothing on. Only `--trace-export`
does.

These variables change nothing, because the program sets the value itself:

| Variable | Fixed value |
|---|---|
| `OTEL_EXPORTER_OTLP_PROTOCOL`, `OTEL_EXPORTER_OTLP_TRACES_PROTOCOL` | OTLP over HTTP, with Protocol Buffers in binary form |
| `OTEL_EXPORTER_OTLP_COMPRESSION`, `OTEL_EXPORTER_OTLP_TRACES_COMPRESSION` | No compression. The program is built without it |
| `OTEL_TRACES_SAMPLER`, `OTEL_TRACES_SAMPLER_ARG` | Every request has a span |
| `OTEL_SERVICE_NAME`, `OTEL_RESOURCE_ATTRIBUTES` | The two attributes of [the resource](#the-resource) |

## Where the signals come from

Both signals are made from the events of the [log](logs.md), and from nothing else. They get every event,
whatever `--log-level` says, also with `off`.

| Event of the log | Metrics | Traces |
|---|---|---|
| `request_finished` | `requests_total`, `request_duration_seconds` | One span |
| `tool_finished` | `tool_calls_total`, `tool_call_duration_seconds` | The tool and its outcome in the span of its request |
| `task_finished` | `tasks_total` | Nothing |
| Every other event | `events_total` | Nothing |

## What no signal holds

An event holds only numbers, and texts that are fixed in the program. So no metric and no span holds any of
these:

- the arguments or the result of a call
- content, such as the text of a resource or a prompt
- a credential, a token, or a header of a request
- the name of a client or of a caller
- the ID of a request of the client, a URI, a path, or a query
- the name of a tool or a method that the program does not have
- the fields `tracestate` and `baggage` of a client

## Metrics

### Names

The name of each metric starts with the name of the project and `_`. The program takes the name from `NAME` in
`src/lib.rs` of its crate. Each character of the name that is not an ASCII letter or digit becomes `_`. If the
name is empty or starts with a digit, `_` comes first.

| Name of the project | Prefix |
|---|---|
| `mcpref` | `mcpref_` |
| `trail-notes` | `trail_notes_` |

[Names of the template](template-names.md) lists the other places that take the name of the project.

### The metrics

| Metric | Type | Unit | Labels | Changes when |
|---|---|---|---|---|
| `mcpref_requests_total` | Counter | Requests | `method`, `outcome` | A request is answered. It goes up by 1 |
| `mcpref_request_duration_seconds` | Histogram | Seconds | `method` | A request is answered. It takes the time of the request |
| `mcpref_tool_calls_total` | Counter | Tool calls | `tool`, `outcome` | A tool call is answered. It goes up by 1 |
| `mcpref_tool_call_duration_seconds` | Histogram | Seconds | `tool` | A tool call is answered. It takes the time of the call |
| `mcpref_tasks_total` | Counter | Tasks | `tool`, `outcome` | The work of a task ends, or the server stops it. It goes up by 1. Only a program with the feature `tasks` has tasks |
| `mcpref_events_total` | Counter | Events | `event`, `subject`, `status` | Any other event of the log happens. It goes up by 1 |

### Labels

| Label | Of | Values |
|---|---|---|
| `method` | Requests | A method of the protocol that the program knows, such as `tools/call` or `resources/read`. `unknown` for every other method |
| `outcome` | Requests | `ok`, `error`, or `panicked` |
| `tool` | Tool calls and tasks | The name of a tool of the program |
| `outcome` | Tool calls and tasks | The `outcome` of the event, as [Logs](logs.md#fields-of-the-log) lists it |
| `event` | Events | The name of the event, such as `http_refused`, `metrics_listening`, or `panic`. [Logs](logs.md#events-of-the-log) lists them |
| `subject` | Events | The `subject` of the event. Empty if it has none |
| `status` | Events | The HTTP `status` of the event. `0` if it has none |

### Groups of the histograms

Both histograms count times in groups with these upper ends, in seconds:

```text
0.001  0.005  0.025  0.1  0.25  0.5  1  2.5  10  30  120  600
```

### The endpoint

| Fact | Value |
|---|---|
| Address | The one that `--metrics` names. It is apart from the address of the transport `http` |
| Method and path | `GET /metrics` |
| Protocol | HTTP/1, without encryption, and without a password or a token |
| Media type of the answer | `application/openmetrics-text; version=1.0.0; charset=utf-8` |
| Clients at once | 16. The next one waits |
| Time for one connection | 10 seconds. The server then closes it |
| Requests on one connection | One |

| Status | When |
|---|---|
| 200 | The answer holds the metrics |
| 403 | The address of `--metrics` is local, and the `Host` of the request is missing, or is neither `localhost` nor a local IP address such as `127.0.0.1` or `[::1]`. The port does not count, and nor does upper or lower case |
| 500 | The metrics cannot be written as text |

With an address that is not local, the server answers every `Host`.

The event `metrics_listening` of the [log](logs.md) has the `port`.

### Example of lines in an answer

```text
mcpref_requests_total{method="resources/read",outcome="ok"} 1
mcpref_tool_calls_total{tool="mcpref_save_note",outcome="ok"} 1
mcpref_tasks_total{tool="test_work",outcome="timed_out"} 1
```

The answer also has a line that starts with `# TYPE` for each metric.

## Traces

### The exporter

| Fact | Value |
|---|---|
| Protocol | OTLP over HTTP, with Protocol Buffers in binary form |
| Address | The one that `--trace-export` names, with its path |
| Sending | In batches, in the background. A batch goes out every 5 seconds, or as soon as 512 spans wait |
| Spans that wait | At most 2,048. A span that finds no room is lost |
| Sampling | Every request has a span |
| Certificates | The authorities that Mozilla trusts, which the program holds, and those of `--ca-file` |
| Redirects | Not followed |
| Time for one answer of the collector | 10 seconds |
| Last spans when the program ends | They have 3 seconds. The rest is lost |

If the collector does not answer, or answers with a status that is not a success, the spans of that batch are
lost. The log gets the event `traces_lost`, and the server goes on.

### The resource

| Attribute | Value |
|---|---|
| `service.name` | The name of the project |
| `service.version` | The version of the program |

The resource has no other attribute.

### The scope

The scope of the tracer is a fixed name, which is the same in every project. [Names of the template](template-names.md)
gives it.

### The span

There is one span for each request that the server answers. No other span exists.

| Part | Value |
|---|---|
| Name | The method, such as `resources/read`. In a tool call, the method, a space, and the tool, such as `tools/call mcpref_save_note` |
| Kind | Server |
| Start | The end, less the time that the request took |
| End | The moment at which the request is finished |
| Parent | The step of the client that the `traceparent` in the `_meta` of the request names. Without a valid one, the span starts a trace of its own |
| Status | Error, with the value of `error.type` as its description, if the request or its tool call failed. Otherwise not set |

| Attribute | Present | Value |
|---|---|---|
| `mcp.method.name` | Always | The method, as in the label `method` |
| `gen_ai.tool.name` | In a tool call of a tool that the program has | The name of the tool |
| `error.type` | If the request or its tool call failed | The outcome of the request if that is a failure, and otherwise the outcome of the tool call. Never `ok`, `input_required`, or `task`, which are no failures |

### The trace of the client

| Rule | Value |
|---|---|
| Form of `traceparent` | Four parts with `-` between them: a version of 2 digits, the trace of 32 digits, the step of 16 digits, and flags of 2 digits. The digits are hexadecimal, in lower case |
| Refused values | The version `ff`. A trace or a step of only zeros. A fifth part with the version `00` |
| Flags | Not used. The span is recorded also if the client did not record its own |
| `tracestate`, `baggage` | Not read |
| In the log | The log never holds the trace |

## Events in the log

[Logs](logs.md#events-of-the-log) describes the events `metrics_listening` and `traces_lost`, which this feature
adds.

## Problems that stop the server

| Problem | Exit code | When |
|---|---|---|
| [`usage-invalid`](errors.md#usage-invalid) | 2 | The value of `--trace-export` or `--metrics` breaks its rules, or `--allow-open-metrics` comes without `--metrics` |
| [`metrics-open`](errors.md#metrics-open) | 2 | The address of `--metrics` is not local, and `--allow-open-metrics` is not given |
| [`address-unusable`](errors.md#address-unusable) | 5 | The server cannot listen on the address of `--metrics` |
| [`traces-invalid`](errors.md#traces-invalid) | 2 | A variable holds headers, and the address of `--trace-export` is neither `https` nor on this computer. Or the exporter cannot start |
| [`certificates-invalid`](errors.md#certificates-invalid) | 4 | The file of `--ca-file` cannot be read, or holds something that is not a valid certificate |

A collector that is away does not stop the server.
