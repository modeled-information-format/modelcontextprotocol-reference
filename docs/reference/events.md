---
id: 90c3d39b-5cef-4581-8256-2c1003346ed6
type: semantic
created: '2027-01-01T05:22:29Z'
modified: '2027-01-01T05:40:00Z'
namespace: reference/mcp-server
diataxis_type: reference
title: "Events"
description: "The types of events, the methods that a client uses to hear of them, their limits, and their errors."
tags:
  - reference
  - mcp
  - events
temporal:
  '@type': TemporalMetadata
  validFrom: '2027-01-01T05:22:29Z'
  recordedAt: '2027-01-01T05:22:29Z'
relationships:
  - type: relates-to
    target: /how-to/publish-events.md
  - type: relates-to
    target: /reference/webhooks.md
  - type: relates-to
    target: /reference/http.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /reference/errors.md
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /explanation/how-the-server-is-built.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "Events"
  entity_type: reference-document
---

# Events

The feature `events` adds the extension `io.modelcontextprotocol/events`. A client hears what happens in another
system: it asks now and then, or it keeps a stream open.

Guide: [Tell clients about events](../how-to/publish-events.md).

<!-- only: events-webhook -->
[Webhooks](webhooks.md) describes the third way, where the server calls an address.
<!-- end: events-webhook -->

## Synopsis

```text
events/list         {cursor?}
events/poll         {name, arguments?, cursor?, maxAgeMs?, maxEvents?}
events/stream       {name, arguments?, cursor?, maxAgeMs?, heartbeatMs?}
events/subscribe    {name, arguments?, delivery, ...}
events/unsubscribe  {name, arguments?, delivery}
```

`server/discover` lists the extension under `capabilities.extensions`, with no settings.

## Types of events

A type of event is a Rust type with the trait `Event` from the crate `mcpref-events`. The template has none of its
own. Each one of a project is a file in `crates/mcpref-custom-events/src/`, and a line in the list `events!` in
`lib.rs` of that crate.

### Parts of a type

| Part | Required | Rules | Meaning |
|---|---|---|---|
| `NAME` | Yes | 1 to 128 characters: ASCII letters, digits, `_`, `-`, `.`, and `/`. Unique in the server | The name that clients use |
| `TITLE` | No | None | A name for people |
| `DESCRIPTION` | Yes | Not empty | What the event is, and when it happens |
| `Arguments` | Yes | Every struct in it has `#[serde(deny_unknown_fields)]`. No `x-mcp-header` | What a client can choose, such as a filter |
| `Payload` | Yes | A struct with named fields. At most 65,536 bytes as JSON | What the client gets |
| `access` | Yes | Answers within 5 seconds | Whether this caller may hear of the event with these arguments: `Access::Allowed` or `Access::Refused` |
| `matches` | Yes | None | Whether these arguments ask for this payload |

A name or a description that breaks its rule stops the build. Two types with one name, or arguments that break their
rule, stop the server at the start with the problem [`parts-invalid`](errors.md#parts-invalid).

### The feed

Each type has one `Feed`. `Feed::new(event, keep)` makes it, and `Registry::add` offers it to clients.

| Fact | Value |
|---|---|
| Where it is | In memory, in this copy of the server |
| How many events it keeps | The latest `keep`, and at least 1 |
| After a restart | It is empty, and cursors from before do not count |

[Little is remembered](../explanation/how-the-server-is-built.md#little-is-remembered) gives the reason.

`publish(id, at, payload)` adds an event, and never waits for a client. It fails in two cases:

| Error | When |
|---|---|
| `PublishError::NotAnObject` | The payload is not a JSON object |
| `PublishError::TooLarge` | The payload has more than 65,536 bytes as JSON |

### The sample of `just new event NAME`

| Part | Value |
|---|---|
| File | `crates/mcpref-custom-events/src/NAME.rs` |
| `NAME` | The name that was given |
| `FEED` | Keeps the latest 1,000 events |
| `Arguments` | `subject`, optional text |
| `Payload` | `subject`, text |
| `access` | `Access::Refused` for everyone |
| `matches` | True without a `subject` in the arguments, or if both subjects are the same |

## Fields of an event

| Field | Type | Meaning |
|---|---|---|
| `eventId` | Text | The ID that the author gave to `publish` |
| `name` | Text | The name of the type |
| `timestamp` | Text | The time that the author gave to `publish`, in UTC |
| `data` | Object | The payload |
| `cursor` | Text | The position after this event. Only in a stream |

## Cursors

A cursor has the form `RUN-POSITION`. `RUN` is 16 hexadecimal digits, and is new at each start of the server.
`POSITION` counts the events of one type in the order of `publish`.

| The request has | The client starts | `truncated` |
|---|---|---|
| No cursor | After the latest event | `false` |
| A cursor that the feed still holds | At the cursor | `false` |
| A cursor from another run, or a position that the feed does not hold | At the oldest event that is kept | `true` |
| A cursor and `maxAgeMs`, and the next events are older than that | After those events | `true` |

`maxAgeMs` has no effect without a cursor.

## Methods

<!-- only: http -->
Over HTTP, every method but `events/list` compares the parameter `name` with the header `Mcp-Name`. It refuses a
request where they differ, or where the header is missing, with the status 400 and the error code `-32020`.
[HTTP](http.md#request) describes the header.
<!-- end: http -->

### `events/list`

| Parameter | Type | Default | Meaning |
|---|---|---|---|
| `cursor` | Text | None | The `nextCursor` of the page before |

| Field of the result | Meaning |
|---|---|
| `events` | Up to 50 types, in the order of their names |
| `nextCursor` | Only if there are more types |

Each type has these fields:

| Field | Meaning |
|---|---|
| `name`, `description` | `NAME` and `DESCRIPTION` |
| `title` | `TITLE`, if the type has one |
| `delivery` | `["push", "poll"]`. `push` stands for `events/stream` |
| `inputSchema` | The JSON Schema of `Arguments` |
| `payloadSchema` | The JSON Schema of `Payload` |

<!-- only: events-webhook -->
With webhooks on, `delivery` is `["push", "poll", "webhook"]` for every type.
<!-- end: events-webhook -->

### `events/poll`

| Parameter | Type | Default | Rules | Meaning |
|---|---|---|---|---|
| `name` | Text | None | Required | The type of event |
| `arguments` | Object | `{}` | As `inputSchema` says. A field that it does not know is refused | The filter |
| `cursor` | Text | None | None | See [Cursors](#cursors) |
| `maxAgeMs` | Whole number | None | 0 or more | Pass over events that are older than this, in milliseconds |
| `maxEvents` | Whole number | 50 | 1 or more. More than 50 counts as 50 | The most events in the answer |

| Field of the result | Meaning |
|---|---|
| `events` | The events that match, in the order of `publish`. Each has the fields of an event, without `cursor` |
| `cursor` | The position for the next poll |
| `truncated` | Whether the client missed events |
| `hasMore` | Whether the feed holds more events already |
| `nextPollMs` | 5000 |

One answer looks at 50 events at most, whether they match or not. It also ends after about 1 MiB of payloads. Polls
have no limit on their number.

### `events/stream`

| Parameter | Type | Default | Rules | Meaning |
|---|---|---|---|---|
| `name` | Text | None | Required | The type of event |
| `arguments` | Object | `{}` | As for `events/poll` | The filter |
| `cursor` | Text | None | None | See [Cursors](#cursors) |
| `maxAgeMs` | Whole number | None | 0 or more | As for `events/poll` |
| `heartbeatMs` | Whole number | 30000 | 1 or more. Less than 5000 counts as 5000, and more than 50000 as 50000 | The longest silence, in milliseconds |

The request stays open, and the server sends notifications. Each one has
`_meta["io.modelcontextprotocol/subscriptionId"]`, which is the ID of the request.

| Notification | Fields | When |
|---|---|---|
| `notifications/events/active` | `cursor`, `truncated`, `heartbeatMs` | First. Again, with `truncated` as `true`, when the feed no longer holds events that the client did not get |
| `notifications/events/event` | The fields of an event | For each event that matches, in the order of `publish` |
| `notifications/events/heartbeat` | `cursor` | When nothing was sent for the time of the heartbeat |
| `notifications/events/terminated` | `error` | The server ends the stream for a reason in [Errors](#errors) |

A stream ends in these cases. The result then has `_meta` with the same ID, and nothing else of the feature.

| Case | Last notification |
|---|---|
| The client cancels the request, or is gone | None |
| The server stops | None |
| `access` answers `Access::Refused` | `terminated`, with the error `-32024` and the reason `access revoked` |
| `access` takes longer than 5 seconds | `terminated`, with the error `-32603` |
| The code of the type panics | `terminated`, with the error `-32603` |
<!-- only: auth -->
| The caller has a token, and the stream has been open for an hour | None |
<!-- end: auth -->

### `events/subscribe` and `events/unsubscribe`

The server checks these in order, and answers with the first error:

| Check | Error |
|---|---|
| The caller has a token | `-32024`, with the reason `webhooks need authorization` |
| The server delivers to webhooks | For `events/subscribe`: `-32023` if there is no such type, and `-32026` otherwise. For `events/unsubscribe`: `-32023`, with the kind `subscription` |

<!-- only: events-webhook -->
[Webhooks](webhooks.md) describes the parameters and the results.
<!-- end: events-webhook -->

## Checks of the access

The server calls `access` of the type:

| Method | When |
|---|---|
| `events/poll` | Once, before it reads the feed |
| `events/stream` | At the start. Before each group of up to 50 events. Inside a group, when the last check is more than 50 seconds old. Before each heartbeat |
| `events/subscribe` | Once, before it hands the request on |

[The author of an event says who may hear of it](../explanation/what-keeps-the-server-safe.md#the-author-of-an-event-says-who-may-hear-of-it)
gives the reason.

## Limits

| Limit | Value | Option | Error when it is met |
|---|---|---|---|
| Streams that are open at once | 64 | `--max-event-streams`, from 1 to 1024 | `-32025`, with the limit `streams` |
| Streams of one caller with a token | A quarter of the limit above, rounded up | None | `-32025`, with the limit `streamsOfCaller` |
| Events in one answer to a poll | 50 | None | None. `hasMore` is `true` |
| Payloads in one answer to a poll | About 1 MiB | None | None. `hasMore` is `true` |
| Types on one page of `events/list` | 50 | None | None. The result has `nextCursor` |
| Size of one payload | 65,536 bytes as JSON | None | `PublishError::TooLarge` for the author |
| Events that a feed keeps | What the author gave to `Feed::new` | None | None. `truncated` is `true` for a client that is behind |
| Time for `access` | 5 seconds | None | `-32603` |

Callers without a token share the first limit, and have none of their own.
[Command line](command-line.md#events) describes the option.

### A slow client

The server waits for a client that reads a stream slowly. It keeps no queue for the client: the events stay in the
feed. If the feed drops events before the client got them, the client gets `notifications/events/active` with
`truncated` as `true`, and the stream goes on from the oldest event that is kept.

## What is logged

The feature adds no event to the log. [Logs](logs.md) lists what each request records.

## Errors

| Code | `data` | When |
|---|---|---|
<!-- only: http -->
| `-32020` | None | Over HTTP, the header `Mcp-Name` is missing, cannot be read, or does not name what `name` names |
<!-- end: http -->
| `-32602` | None | A parameter or an argument is wrong. The message names the place |
| `-32023` | `{"kind": "event"}` | There is no type with this name |
| `-32023` | `{"kind": "subscription"}` | There is no such subscription |
| `-32024` | `{"reason": "no access"}` | `access` refused the caller |
| `-32024` | `{"reason": "access revoked"}` | `access` refused the caller while a stream was open |
| `-32024` | `{"reason": "webhooks need authorization"}` | The caller of `events/subscribe` or `events/unsubscribe` has no token |
| `-32025` | `{"limit": NAME, "max": NUMBER}` | A limit is met. See [Limits](#limits) |
| `-32026` | `{"feature": "deliveryMode", "value": MODE}` | The server does not deliver in this way |
| `-32603` | None | `access` took longer than 5 seconds, or the code of the type panicked |
