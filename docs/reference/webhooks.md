---
id: ffe1b69a-5314-4511-86ab-7c5142ba4da9
type: semantic
created: '2027-01-01T05:22:29Z'
modified: '2027-01-01T05:40:00Z'
namespace: reference/mcp-server
diataxis_type: reference
title: "Webhooks"
description: "The options, the subscription, the request and its signature, the retries, the limits, and the errors of webhooks."
tags:
  - reference
  - mcp
  - webhooks
  - events
temporal:
  '@type': TemporalMetadata
  validFrom: '2027-01-01T05:22:29Z'
  recordedAt: '2027-01-01T05:22:29Z'
relationships:
  - type: relates-to
    target: /how-to/send-events-to-webhooks.md
  - type: relates-to
    target: /reference/events.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /reference/errors.md
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "Webhooks"
  entity_type: reference-document
---

# Webhooks

The feature `events-webhook` adds the delivery mode `webhook` to every type of [event](events.md). The server then
sends each event as an HTTPS request to an address that the client names.

Guide: [Send events to webhooks](../how-to/send-events-to-webhooks.md).

## Synopsis

```text
events/subscribe    {name, arguments?, cursor?, maxAgeMs?, ttlMs?, delivery: {mode, url, secret}}
events/unsubscribe  {name, arguments?, delivery: {url}}
```

## Options

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--max-webhooks NUMBER` | 1000 | From 1 to 10000 | How many subscriptions there may be. One caller can have a tenth of them, rounded up |
| `--trust-webhook-host URL` | None | `https`, a host, and a port if there is one. No user name, no path but `/`, and no query. Can be repeated | Send no first message to the addresses on this host and port. The port is 443 unless given |
| `--ca-file PATH` | None | A PEM file with certificates and nothing else | Also trust these certificate authorities for the receivers |

Without `--issuer`, the server delivers to no webhooks, and the first two options have no effect. The feature reads no
environment variable. A proxy that the environment names is not used.
[Command line](command-line.md#webhooks) lists the options beside those of the other features.

A host is compared in lower case and without a dot at its end.

## Who can subscribe

| Check | Source of the answer |
|---|---|
| The caller has a token that the server accepts | Authorization |
| The caller may hear of the event with these arguments | `access` of the type of event |

The feature checks no scope of its own. Only the caller who made a subscription can renew or end it.

## `events/subscribe`

### Parameters of `events/subscribe`

| Parameter | Type | Default | Rules | Meaning |
|---|---|---|---|---|
| `name` | Text | None | Required | The type of event |
| `arguments` | Object | `{}` | As the `inputSchema` of the type says | The filter |
| `cursor` | Text | None | Counts for a new subscription only | Where to start. See [Cursors](events.md#cursors) |
| `maxAgeMs` | Whole number | None | 0 or more. Counts for a new subscription only | Pass over events that are older than this |
| `ttlMs` | Whole number | 3600000 | 1 or more. Less than 60000 counts as 60000, and more than 3600000 as 3600000 | How long the subscription lasts, in milliseconds |
| `delivery.mode` | Text | None | Required. `webhook` | The way of delivery |
| `delivery.url` | Text | None | Required. See [The address](#the-address) | Where the events go |
| `delivery.secret` | Text | None | Required. `whsec_` and the standard Base64 form of 24 to 64 bytes | The key of the signature |

### Result of `events/subscribe`

| Field | Meaning |
|---|---|
| `id` | The ID of the subscription: `sub_` and 32 hexadecimal digits |
| `refreshBefore` | The time at which the subscription ends, in UTC |
| `cursor` | The position of the subscription. Everything before it has arrived, or was given up |
| `truncated` | Whether the client missed events. Always `false` for a renewal |
| `deliveryStatus` | Only for a renewal. See the next table |

| Field of `deliveryStatus` | Meaning |
|---|---|
| `active` | `true` |
| `lastDeliveryAt` | The time of the last message that arrived, or `null` |
| `lastError` | The reason why the last attempt failed, or `null`. See [Answers of the receiver](#answers-of-the-receiver) |
| `failedSince` | The time of the first failure since the last message that arrived. Left out if the last attempt arrived |

### The ID and the renewal

The ID follows from the name of the caller, `delivery.url` as it was written, `name`, and `arguments`. The order of
the fields in `arguments` does not count. The ID is no secret.

A request with the ID of a subscription that is not over renews it:

| Part | Effect of a renewal |
|---|---|
| The end | The new time counts at once, also if it is earlier |
| `delivery.secret` | A new one counts at once. The one before also signs for 600 seconds more |
| `cursor`, `maxAgeMs` | No effect. The subscription goes on where it is |
| The first message | Not sent |

## `events/unsubscribe`

| Parameter | Type | Rules | Meaning |
|---|---|---|---|
| `name` | Text | Required | As in the subscription |
| `arguments` | Object | As in the subscription | As in the subscription |
| `delivery.url` | Text | Required. As in the subscription | As in the subscription |

The result is empty. The server starts no new attempt for the subscription.

## The address

The server checks `delivery.url` itself when it reads the request:

| Rule | Error if it is broken |
|---|---|
| It can be read as an address | `-32602` |
| The scheme is `https` | `-32602` |
| It has a host | `-32602` |
| It has no user name and no password | `-32602` |
| It has at most 2,048 bytes | `-32602` |

The server checks where the address leads for each new subscription, and again for each request that it sends:

| Rule | What the client hears if it is broken |
|---|---|
| Every IP address that the name leads to is public | `connection_refused` |
| The certificate is valid for an authority that the server trusts | `tls_error` |

The server connects only to an IP address that it checked. It makes a new connection for each request.

### IP addresses that are not public

| Kind | Ranges |
|---|---|
| IPv4 | `0.0.0.0/8`, `10.0.0.0/8`, `100.64.0.0/10`, `127.0.0.0/8`, `169.254.0.0/16`, `172.16.0.0/12`, `192.0.0.0/24`, `192.0.2.0/24`, `192.88.99.0/24`, `192.168.0.0/16`, `198.18.0.0/15`, `198.51.100.0/24`, `203.0.113.0/24`, and `224.0.0.0/3` |
| IPv6 | Everything outside `2000::/3`, with the exception in the next row. Inside it: `2001::/23`, `2001:db8::/32`, `2002::/16`, and `3fff::/20` |
| IPv6 that holds an IPv4 address | An address in `::ffff:0:0/96` or `64:ff9b::/96` counts as the IPv4 address in it |

[Webhooks go only outside](../explanation/what-keeps-the-server-safe.md#webhooks-go-only-outside) gives the reason.

### Redirects

The server follows no redirect. A status from 300 to 399 counts as any other status that is not from 200 to 299.

## The first message

The server sends a message of the type `verification` before it makes a new subscription, once, with no further
attempt. The subscription is made only if the answer meets all of these rules:

| Rule | Value |
|---|---|
| Status | From 200 to 299 |
| Body | JSON, with the text of `challenge` from the message in the field `challenge` |
| Size of the body | At most 16 KiB |
| Time | 5 seconds, from the first look at the address to the last byte |

No first message is sent in two cases. The server then only checks where the address leads.

| Case |
|---|
| The host and the port are trusted with `--trust-webhook-host` |
| The caller already has a subscription with exactly this `delivery.url` |

## The request that the server sends

| Part | Value |
|---|---|
| Method | `POST` |
| Address | `delivery.url` |
| Body | One JSON object. See [Messages](#messages) |
| Time limit | 5 seconds |

### Headers

The feature sets these headers:

| Header | Value |
|---|---|
| `content-type` | `application/json` |
| `webhook-id` | The ID of the message. It is the same for each attempt |
| `webhook-timestamp` | The time of this attempt, in seconds since 1970-01-01 UTC |
| `webhook-signature` | See [The signature](#the-signature) |
| `x-mcp-subscription-id` | The `id` of the subscription |

### Messages

| Message | `webhook-id` starts with | Body |
|---|---|---|
| An event | `msg_` | `eventId`, `name`, `timestamp`, `data`, and `cursor`. See [Fields of an event](events.md#fields-of-an-event) |
| The first message | `msg_verification_` | `{"type": "verification", "challenge": TEXT}` |
| The client missed events | `msg_gap_` | `{"type": "gap", "cursor": TEXT}` |
| The server ended the subscription | `msg_terminated_` | `{"type": "terminated", "error": {"code": NUMBER, "message": TEXT, "data": OBJECT}}` |

After its start, each ID has 32 hexadecimal digits. The `cursor` in a message is one that the client can keep:
everything before it has arrived, or was given up.

## The signature

The signature follows [Standard Webhooks](https://www.standardwebhooks.com).

| Part | Value |
|---|---|
| Algorithm | HMAC with SHA-256 |
| Key | The bytes that the Base64 part of `delivery.secret` stands for |
| What is signed | The value of `webhook-id`, a dot, the value of `webhook-timestamp`, a dot, and the bytes of the body |
| Form | `v1,` and the standard Base64 form of the result |
| Header | `webhook-signature` |

For 600 seconds after a renewal with a new secret, the header holds two signatures with a space between them: first
that of the new secret, then that of the one before.

A message is genuine if a signature that the receiver computes in this way, with a secret of the subscription, is
the same as one of the signatures in the header.

## Delivery

### Order

The server reads the events in the order in which they were published. Up to 8 messages of one subscription are on
their way at once, or wait for their next attempt. Each one has its attempts by itself, so messages can arrive in
another order.

### Attempts

A message has up to five attempts. Before each one, the server waits, and then calls `access` of the type of event.

| Attempt | Wait before it |
|---|---|
| 1 | None |
| 2 | 5 seconds |
| 3 | 30 seconds |
| 4 | 120 seconds |
| 5 | 300 seconds |

The wait starts when the attempt before has ended. An attempt also waits for a free place. See [Limits](#limits).
After the fifth attempt the message is given up, and the subscription goes on.

A message of the type `terminated` has one attempt.

### Answers of the receiver

| What happens | `lastError` | Next |
|---|---|---|
| A status from 200 to 299 | `null` | The message has arrived |
| The status 410 or 413 | `http_4xx` | The message is given up at once |
| A status from 500 to 599 | `http_5xx` | Another attempt |
| Any other status | `http_4xx` | Another attempt |
| No connection, or an address that is not public | `connection_refused` | Another attempt |
| No answer within 5 seconds | `timeout` | Another attempt |
| No safe connection, such as a bad certificate | `tls_error` | Another attempt |
| `access` takes longer than 5 seconds | `timeout` | Nothing is sent. Another attempt |
| `access` answers `Access::Refused` | Not changed | The subscription ends |

The server reads at most 16 KiB of an answer, and uses its body only for the first message.

### When a subscription ends

| Case | Message of the type `terminated` | `outcome` of `webhook_ended` |
|---|---|---|
| The client sends `events/unsubscribe` | None | `ok` |
| The time in `refreshBefore` has come | None | `timed_out` |
| `access` answers `Access::Refused` before an attempt | With the error `-32024` and the reason `access revoked` | `refused` |
| The code of the type of event panics | With the error `-32603` | `panicked` |
| The server stops | None | `aborted` |

A message that is given up does not end the subscription.

## Limits

| Limit | Value | Option | Error when it is met |
|---|---|---|---|
| Subscriptions | 1000 | `--max-webhooks` | `-32025`, with the limit `subscriptions` |
| Subscriptions of one caller | A tenth of the limit above, rounded up | None | `-32025`, with the limit `subscriptions` |
| Time that a subscription lasts | From 60 to 3,600 seconds | None | None |
| Messages of one subscription that are on their way or wait | 8 | None | None. The next events wait in the feed |
| Deliveries of one caller on their way at once | 8 | None | None. The next one waits |
| First messages and checks of an address of one caller on their way at once | 4 | None | `-32025`, with the limit `verificationsAtOnce`, after 10 seconds |
| Requests of all callers on their way at once | 64 | None | For a new subscription: `-32025`, with the limit `requestsAtOnce`, after 10 seconds. A delivery waits |
| First messages of one caller in a minute | 30 | None | `-32025`, with the limit `verificationsPerMinute` |
| First messages of one caller to one host in a minute | 10 | None | `-32025`, with the limit `verificationsPerMinute` |
| First messages to one host in a minute | 60 | None | `-32025`, with the limit `verificationsPerMinute` |
| Length of `delivery.url` | 2,048 bytes | None | `-32602` |
| Time for one request, and for `access` | 5 seconds each | None | See [Answers of the receiver](#answers-of-the-receiver) |

The `max` in the error is the value of the limit that was met.

## What is stored

Subscriptions are in memory, in this copy of the server. A restart loses them.

| What | How long |
|---|---|
| The ID, the name of the caller, and the address | Until the subscription ends |
| The secret | Until the subscription ends, or for 600 seconds after a renewal replaced it |
| The position, and the fields of `deliveryStatus` | Until the subscription ends |
| The events | As long as the feed keeps them. See [The feed](events.md#the-feed) |

## What is logged

| Event | Fields of the feature | When |
|---|---|---|
| `webhook_started` | `subject` | A new subscription gets events from now on |
| `webhook_ended` | `subject`, `outcome` | A subscription is over. See [When a subscription ends](#when-a-subscription-ends) |
| `webhook_given_up` | `subject` | A message did not arrive in five attempts |

`subject` is the name of the type of event. [Logs](logs.md) describes the other fields.

These events never hold the address, the secret, the ID of the subscription, the name of the caller, the payload, or
the answer of the receiver. The client also never gets the answer of the receiver: it gets one of the words in
[Answers of the receiver](#answers-of-the-receiver), or `challenge_failed`.

## Errors

### At the start

| Problem | When |
|---|---|
| [`usage-invalid`](errors.md#usage-invalid) | `--max-webhooks` or `--trust-webhook-host` breaks its rule |
| [`certificates-invalid`](errors.md#certificates-invalid) | The file of `--ca-file` cannot be used |
| [`parts-invalid`](errors.md#parts-invalid) | The system gives no random numbers |

### For a request

[Errors of events](events.md#errors) lists the errors that come before these.

| Code | `data` | When |
|---|---|---|
| `-32602` | None | `delivery.url`, `delivery.secret`, `ttlMs`, or another parameter is wrong. The message names the place |
| `-32023` | `{"kind": "subscription"}` | `events/unsubscribe` names no subscription of this caller that is not over |
| `-32025` | `{"limit": NAME, "max": NUMBER}` | A limit is met. See [Limits](#limits) |
| `-32026` | `{"feature": "deliveryMode", "value": MODE}` | `delivery.mode` is not `webhook` |
| `-32027` | `{"reason": "challenge_failed"}` | The answer to the first message broke a rule of its status or its body |
| `-32027` | `{"reason": "connection_refused"}` | Nothing answers at the address, or the address is not public |
| `-32027` | `{"reason": "timeout"}` | The address did not answer within 5 seconds |
| `-32027` | `{"reason": "tls_error"}` | There is no safe connection to the address |
