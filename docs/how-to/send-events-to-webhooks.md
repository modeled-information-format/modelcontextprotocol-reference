---
id: daf026da-dc65-4306-83f1-32a1ddc6a051
type: procedural
created: '2026-12-29T22:38:57Z'
modified: '2027-01-01T06:10:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to send events to webhooks"
description: "Let the server call an address that the client names."
tags:
  - how-to
  - mcp
  - send-events-to-webhooks
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /how-to/publish-events.md
  - type: relates-to
    target: /how-to/check-callers.md
  - type: relates-to
    target: /how-to/serve-over-http.md
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /reference/webhooks.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to send events to webhooks"
  entity_type: how-to-guide
---

# How to send events to webhooks

Do this when a client is to hear of events without staying connected. The server then sends them to an address that the
client names.

## Prerequisites

- This project with the feature `events-webhook`, which turns on `events`, `http`, and `auth`
- An [event](publish-events.md)
- An authorization server, and the settings to [check who calls](check-callers.md). Without authorization, the server does
  not offer webhooks
- A client that can subscribe, and a receiver at a public `https` address
<!-- only: input -->
- With the feature `input`, a key. [Serve clients over HTTP](serve-over-http.md#try-it-on-this-computer) says how to make
  and use one
<!-- end: input -->

## Turn webhooks on

1. Let the server reach the public internet over HTTPS. It does not use a proxy for webhooks.
2. If a company's own authority signed the certificate of a receiver, get its file. You add it with `--ca-file` in the next
   step.
3. Start the server with the feature:

   ```bash
   cargo run --features events-webhook -- http \
     --public-url https://mcp.example.com/mcp --issuer https://login.example.com
   ```

4. Look at the list of events. `events/list` now shows `webhook` as a way of delivery for each one.

You write nothing more. Every event that a client can poll can also go to a webhook, and `access` in the event decides
who may have it.

## What the client does

1. Set the receiver up to:
   - answer the first message, which has the type `verification`, by sending its `challenge` back as
     `{"challenge": "..."}`
   - check the signature of every message with the secret, as [Standard Webhooks](https://www.standardwebhooks.com)
     describes
   - answer with a status from 200 to 299 within 5 seconds, once it has stored the message. It answers with 410 if it does
     not want the message again
   - answer at the address itself. The server follows no redirect
   - order events by the time in them, because they can arrive in another order
2. Make a secret: `whsec_` followed by the Base64 form of 24 to 64 random bytes.
3. Send `events/subscribe` with the event, its arguments, the address, and the secret. The address has to be `https`, with
   at most 2,048 bytes and no user name or password. The answer has the time until which the subscription lasts, which is
   a minute at least and an hour at most.
4. Renew the subscription before that time, with the same request and a valid token. If the answer has no `deliveryStatus`,
   the server had lost the subscription, and this is a new one.
5. To end the subscription, send `events/unsubscribe`.

When the receiver has answered the first message, the [log](../reference/logs.md) has the event `webhook_started`. The
receiver now gets each new event.

## Trust a host

Do this only if all addresses on a host belong to you. The server then does not ask them first.

1. Add the host to the options of the server. This covers one port, which is 443 unless you give another:

   ```bash
   --trust-webhook-host https://hooks.example.com
   ```

2. Subscribe with an address on that host. The receiver gets events without a first message of the type `verification`.

## What to keep in mind

- **Use only addresses on the public internet.** The server refuses one that leads to a private or local network, also on a
  host that you trust. The client hears only that the address did not answer.
  [Webhooks go only outside](../explanation/what-keeps-the-server-safe.md#webhooks-go-only-outside) says why.
- **Run one copy of the server.** Subscriptions are in memory. A restart loses them, and another copy does not know them.
- **Renew with a time that is long enough.** A renewal with a shorter `ttlMs` shortens the subscription at once.
- **If `lastError` is `http_4xx`,** the address may redirect. Use the address that it leads to.
- **If `lastError` is `timeout`,** the receiver did not answer within 5 seconds, or `access` took longer than that. Make the
  slow one faster.
- **If the log has `webhook_given_up`,** an event did not arrive in five attempts. The waits between them add up to 455
  seconds, so this takes at least about 8 minutes, and longer when the receiver answers slowly. The client can still
  get it with `events/poll` and a cursor from before the event, as long as the feed holds it. To renew with an old cursor
  does not help.
- **If the log has `webhook_ended` with `panicked`,** the code of the event failed, and its subscriptions are over. Correct
  the code. The client got the error `-32603`.
- **If a subscription is refused with `verificationsPerMinute`,** too many new addresses were asked in this minute,
  for this caller or on this host. Wait a minute, or trust the host.
- **If there are too many subscriptions,** change the limit with `--max-webhooks`.
  [Command line](../reference/command-line.md) describes this option and the others.

[Webhooks](../reference/webhooks.md) lists the request, its signature, the attempts, the limits, and the errors.
