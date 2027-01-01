---
id: cd4f4ce3-256b-4ce7-8283-885f0017e6e3
type: procedural
created: '2026-12-29T22:38:56Z'
modified: '2027-01-01T05:40:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to tell clients about events"
description: "Let clients hear what happens in another system."
tags:
  - how-to
  - mcp
  - publish-events
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /how-to/send-events-to-webhooks.md
  - type: relates-to
    target: /how-to/serve-over-http.md
  - type: relates-to
    target: /explanation/how-the-server-is-built.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /reference/events.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to tell clients about events"
  entity_type: how-to-guide
---

# How to tell clients about events

Do this when clients are to hear of something that happens in another system, such as a new incident. A client can ask for
the news now and then, or keep a stream open.

<!-- only: events-webhook -->
The server can also [send events to a webhook](send-events-to-webhooks.md).
<!-- end: events-webhook -->

## Prerequisites

- This project with the feature `events`, and a terminal in its root folder
- The tools that [CONTRIBUTING.md](../../CONTRIBUTING.md) lists
- A source of the news, such as another system that your code can ask
<!-- only: http -->
<!-- only: input -->
- To start the server over HTTP with the feature `input`, a key.
  [Serve clients over HTTP](serve-over-http.md#try-it-on-this-computer) says how to make and use one
<!-- end: input -->
<!-- end: http -->

## Create and publish the event

1. Create the event. This makes one file and adds one line to the list in
   `crates/mcpref-custom-events/src/lib.rs`:

   ```bash
   just new event incident_opened
   ```

2. Open `crates/mcpref-custom-events/src/incident_opened.rs`. Change:
   - `DESCRIPTION`, to say what the event is and when it happens. A model reads it to choose the event.
   - `Arguments`, to what a client can choose. The comment of each field becomes its description. Every struct
     in it needs `#[serde(deny_unknown_fields)]`, or the server does not start. In an enum with a tag, write a variant
     without fields as `All {}`, not `All`: the server cannot see this mistake.
   - `Payload`, to what the client gets: enough to know what happened, and not the full content. A tool can give
     the rest. The limit is 64 KiB.
   - `access`, to say who may hear of the event. Until you do, the answer is nobody. If you cannot find out,
     refuse. Let it answer within 5 seconds, because the server asks often. After that, or if your code panics, the
     client gets an error and no events, and a stream ends.
   - `matches`, to say whether the client's arguments ask for this one.
3. Correct the tests at the end of the file.
4. Publish what happens, after it happened:

   ```rust
   FEED.publish(id, Timestamp::now(), Payload { subject })?;
   ```

   `Timestamp` comes from `mcpref_events`. If the other system says when it happened, use that time.
   Take the ID from the other system, too, so that a client can tell when it hears of an event twice. You can publish in
   a tool or in a thread. `register` in the same file is the place to start a thread that asks another system for its
   news.

5. Run the checks:

   ```bash
   just check
   ```

6. Start the server with the feature:

   <!-- only: stdio -->
   ```bash
   cargo run --features events -- stdio
   ```

   <!-- end: stdio -->
   <!-- only: http -->

   Over HTTP:

   ```bash
   cargo run --features events,http -- http
   ```

   <!-- only: server-card -->
   With the feature `server-card` it also needs `--public-url http://localhost:8080/mcp`.
   <!-- end: server-card -->
   <!-- end: http -->
7. Ask for `events/list` with a client. The answer names your event, and clients can now hear of it.

<!-- only: tools -->
## Publish from a tool

1. In `crates/mcpref-custom/Cargo.toml`, add this line under `[dependencies]`:

   ```toml
   mcpref-custom-events.workspace = true
   ```

2. In the tool, publish to the feed:

   ```rust
   let now = mcpref_custom_events::Timestamp::now();
   let told = mcpref_custom_events::incident_opened::FEED.publish(id, now, payload);
   told.map_err(|error| ToolError::new(error.to_string()))?;
   ```

   This fails only if the payload is too large, or is not a struct with named fields. If the tool has made its
   change by then, say so in the error, so that the client does not make it twice.

Without the feature `events` the tool still works, but no client can hear of the event.
<!-- end: tools -->

## What to keep in mind

- **Do not trust the name of a caller without authorization.** It is then only what the client says. Trust it only if
  `caller.is_verified()` is true.
- **Run one copy of the server, or publish the same events to each.** Each copy has its own feed, in memory. It keeps the
  latest 1,000 events unless you change that number in the file.
  [Little is remembered](../explanation/how-the-server-is-built.md#little-is-remembered) says why.
- **Treat an event as data from outside.** A model may read it, as it may read the result of a tool.
- **Once clients use an event, only add to it.** If an old client would fail, make an event with a new name.
- **If clients are told to try again**, too many streams may be open. `--max-event-streams` changes the limit.
  [Command line](../reference/command-line.md) describes it.
<!-- only: auth -->
- **Expect a stream to end after an hour with authorization on.** The client then opens a new one with a valid token, and
  goes on from its cursor.
<!-- end: auth -->

[Events](../reference/events.md) lists every method, limit, and error.
