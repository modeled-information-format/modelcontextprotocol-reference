---
diataxis_type: how-to
---

# Send events to webhooks

With a webhook, the server sends events to an address that the client names. The client need not stay connected. This
needs the feature `events-webhook`, which turns on `events`, `http`, and `auth`.

First [create an event](publish-events.md) and [turn authorization on](check-callers.md). Without authorization the
server does not offer webhooks, because it could not tell whose subscription it is.

1. Start the server with the feature:

   ```bash
   cargo run --features events-webhook -- http \
     --public-url https://mcp.example.com/mcp --issuer https://login.example.com
   ```

   <!-- only: input -->
   With the feature `input` it also needs a key. See [Serve clients over HTTP](serve-over-http.md).
   <!-- end: input -->
2. Let the server reach the public internet over HTTPS. It does not use a proxy for webhooks, because a proxy would
   look up the address again and could end up elsewhere.
3. Look at the list of events. `events/list` now shows `webhook` as a way of delivery for each one.

You write nothing more. Every event that a client can poll can also go to a webhook, and `access` in the event decides
who may have it.

## What the client does

The client sends `events/subscribe` with the event, its arguments, an address, and a secret. It gets the time until
which the subscription lasts, and renews it before then with the same request. `events/unsubscribe` ends it.

The address has to be `https`, with at most 2,048 bytes and no user name or password. The secret is `whsec_` followed
by the Base64 form of 24 to 64 random bytes.

The receiver at the address has to:

- answer the first message, which has the type `verification`, by sending its `challenge` back as
  `{"challenge": "..."}`
- check the signature of every message with the secret, as [Standard Webhooks](https://www.standardwebhooks.com)
  describes
- answer with a status from 200 to 299 within 5 seconds, once it has stored the message. It answers with 410 if it does
  not want the message again

## Trust a host

If all addresses on a host belong to you, the server need not ask them first. This covers one port, which is 443 unless
you give another:

```bash
--trust-webhook-host https://hooks.example.com
```

The server still checks where the address leads.

## What to keep in mind

- **Only the public internet.** The server refuses an address that leads to a private or local network. It looks each
  time that it sends something, and follows no redirect. The client hears only that the address did not answer.
- **An address that redirects** shows as `http_4xx` in `lastError`, because the specification has no word for it.
- **Subscriptions are in memory.** A restart loses them, and another copy of the server does not know them, so run one
  copy. A client notices when it renews: the answer then has no `deliveryStatus`.
- **A subscription lasts an hour at most**, and a minute at least. The client then has to come back with a valid token.
- **An event is sent up to five times**, over about 8 minutes, and is then given up. The log says so with
  `webhook_given_up`. The client can still get it with `events/poll` and a cursor from before the event, as long as
  the feed holds it. To renew with an old cursor does not help, because a subscription goes on where it is.
- **Events can arrive in another order**, because each one is sent by itself. The time in the event says when it
  happened.
- **If a caller loses access**, the server sends nothing more, except one message that the subscription is over. It asks
  `access` before each delivery. If the answer takes longer than 5 seconds, that attempt sends nothing, and the
  client sees `timeout` in `lastError`.
- **If the code of the event panics**, its subscriptions end with the same kind of message, and the error in it is
  `-32603`. The log has `webhook_ended` with `panicked`.
- **One caller cannot hold up the others.** It has at most 8 deliveries and 4 first checks on their way at once, and
  the rest of its own wait.
- **New addresses are asked slowly.** In a minute, the server asks at most 30 for one caller, 10 for one caller on one
  host, and 60 on one host. More are refused with `verificationsPerMinute`. Addresses on a host that you trust are not
  asked, so they do not count.
- There can be 1,000 subscriptions, and one caller can have a tenth of them. `--max-webhooks` changes that.
- To trust the certificate authority of a company, use `--ca-file`.
