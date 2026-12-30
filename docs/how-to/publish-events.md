---
diataxis_type: how-to
---

# Tell clients about events

An event is something that happens in another system, such as a new incident. A client can ask for the news now and
then, or keep a stream open. This needs the feature `events`.

<!-- only: events-webhook -->
The server can also [send events to a webhook](send-events-to-webhooks.md).
<!-- end: events-webhook -->

1. Create the event. This makes one file and adds one line to the list in
   `crates/mcpref-custom-events/src/lib.rs`:

   ```bash
   just new event incident_opened
   ```

2. Open `crates/mcpref-custom-events/src/incident_opened.rs`. Change:
   - `DESCRIPTION`, to say what the event is and when it happens. A model reads it to choose the event.
   - `Arguments`, to what a client can choose. The comment of each field becomes its description. Every struct
     in it needs `#[serde(deny_unknown_fields)]`, or the server does not start. Otherwise a misspelled filter
     would give the client more than it asked for. In an enum with a tag, write a variant without fields as `All {}`,
     not `All`: the server cannot see that `All` ignores other names.
   - `Payload`, to what the client gets: enough to know what happened, and not the full content. A tool can give
     the rest. The limit is 64 KiB.
   - `access`, to say who may hear of the event. Until you do, the answer is nobody. If you cannot find out,
     refuse. The server asks this for each poll. For a stream it asks at the start, before it sends events, and
     at least once a minute while the client keeps up.
     <!-- only: events-webhook -->
     For a webhook it asks when the client subscribes, and before each delivery.
     <!-- end: events-webhook -->
   - `matches`, to say whether the client's arguments ask for this one.
3. Correct the tests at the end of the file.
4. Publish what happens, after it happened:

   ```rust
   FEED.publish(id, Timestamp::now(), Payload { subject })?;
   ```

   `Timestamp` comes from `mcpref_events`. If the other system says when it happened, use that time.
   Take the ID from the other system, too. A client that hears of an event twice can then tell. Publishing never waits
   for a client, so you can do it in a tool or in a thread. `register` in the same file is the place to start a
   thread that asks another system for its news.

5. Run the checks:

   ```bash
   just check
   ```

6. Start the server with the feature. A client finds the event with `events/list`:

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

   <!-- only: input -->
   With the feature `input` it also needs a key. See [Serve clients over HTTP](serve-over-http.md#try-it-on-this-computer).
   <!-- end: input -->
   <!-- only: server-card -->
   With the feature `server-card` it also needs `--public-url http://localhost:8080/mcp`.
   <!-- end: server-card -->
   <!-- end: http -->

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

- **Without authorization, everybody is a stranger.** The name of the caller is then only what the client says.
  Trust it only if `caller.is_verified()` is true.
- **The feed is in memory.** It keeps the latest 1,000 unless you change that number in the file. A client that is
  further behind, or that comes back after a restart, is told that it missed something. It then gets what is still
  there. Another copy of the server has its own feed, so run one copy, or publish the same events to each.
- **An event is data from outside.** A model may read it, so treat it as you would the result of a tool.
- **Once clients use an event, only add to it.** If an old client would fail, make an event with a new name.
- At most 64 streams can be open at once. `--max-event-streams` changes that. A caller with a token can have a quarter
  of them. Polls have no such limit.
- If `access` takes longer than 5 seconds, or your code panics, the client gets an error, and a stream ends with that
  error. Nothing is sent, because nobody knows who may have it.
- With authorization on, a stream ends after an hour, because the token may have expired. The client opens a new
  one with a valid token, goes on from its cursor, and misses nothing.
