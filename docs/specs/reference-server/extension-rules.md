---
id: 74033b9d-2082-4018-9dce-b499d38fde44
type: semantic
created: '2026-12-29T22:38:57Z'
modified: '2026-12-30T03:29:01Z'
namespace: specs/mcp-server
diataxis_type: reference
title: "Rules of the Events and Server Cards extensions"
description: "Each rule that the two extensions state for a server with the word MUST, and the test that shows it."
tags:
  - specs
  - mcp
  - extension-rules
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:29:01Z'
  recordedAt: '2026-12-30T03:29:01Z'
relationships:
  - type: relates-to
    target: /specs/reference-server/design.md
---

# Rules of the Events and Server Cards extensions

The conformance suite has no scenarios for these two extensions. So this page lists each rule that their
specifications state for a server with the word "MUST", and the test that shows it. It is the gate of Phase 5.

`just check` fails if a test or file named here does not exist, or if a rule has neither one nor a reason that starts
with "Does not apply", or with "Known gap" and the date on which the owner accepted it. A row can also explain itself. The first word of each test is its crate,
without `mcpref-`.

## Events

From [ext-events](https://github.com/modelcontextprotocol/ext-events), commit
`537c03d0815f422ce2b347651185164d53abbd32`.

### All ways of delivery

| Rule | Test, or why it does not apply |
|---|---|
| Without the extension, answer `events/*` with `-32601` | `scripts/features.mjs` asks a program without the feature |
| Check that the caller may hear of the event with these arguments | `events: a_request_that_cannot_be_met_says_why`, `events-webhook: only_a_caller_who_may_hear_of_it_can_subscribe` |
| Treat a missing `cursor` as `null` | `events: a_client_without_a_cursor_starts_now` |
| Set `truncated` after a limit of the server's own to what it replays | `events: a_client_that_missed_something_is_told`, `events-webhook: the_client_hears_that_it_missed_something` |
| Refuse a request whose `Mcp-Name` differs from the name in it | `http: a_name_in_the_header_that_is_not_that_of_the_request_is_refused` |
| Do not end subscriptions when a type of event only gains something | Does not apply. The list is part of the program, so a change comes with a restart |

### Streams

| Rule | Test, or why it does not apply |
|---|---|
| Send something at regular times when nothing happens | `events: a_silent_stream_has_a_heartbeat` |
| When the client leaves or cancels, stop and free what the stream used | `conformance: a_client_that_leaves_makes_room_for_another`, `events: the_streams_have_a_limit_and_a_cancelled_one_makes_room` |
| Do not count a stream in a general limit for requests | There is no such limit: only tool calls and streams have one, each their own. `events: the_streams_have_a_limit_and_a_cancelled_one_makes_room` |

### Webhooks

| Rule | Test, or why it does not apply |
|---|---|
| Refuse a caller without authorization with `Forbidden` | `events-webhook: only_a_caller_who_may_hear_of_it_can_subscribe`, `server: nobody_can_subscribe_over_standard_input` |
| Refuse a secret that is not `whsec_` and the Base64 form of 24 to 64 bytes | `events-webhook: a_wrong_request_is_refused`, `events-webhook: only_a_secret_of_the_right_form_counts` |
| Refuse an address without `https` with `InvalidParams` | `events-webhook: a_wrong_request_is_refused` |
| Check where the address leads, also at each delivery | `https: an_address_inside_is_never_connected_to`, `https: only_the_public_internet_is_public`, `events-webhook: a_trusted_host_is_not_asked_but_still_checked` |
| Follow no redirect | `https: a_redirect_is_not_followed` |
| Send nothing before the address has agreed | `events-webhook: an_address_that_does_not_agree_gets_nothing` |
| Ask the address in the same protected way | `events-webhook: an_address_that_does_not_agree_gets_nothing`. Both use the same function, `Office::send` |
| Put `webhook-id`, `webhook-timestamp`, `webhook-signature`, and `X-MCP-Subscription-Id` in each message | `events-webhook: an_address_gets_signed_events_after_it_agreed` |
| Make the ID of a message without the ID of the event | `events-webhook: an_address_gets_signed_events_after_it_agreed`, `events-webhook: no_name_comes_twice` |
| Sign again, with a new time, at each attempt | `events-webhook: an_event_is_sent_again_until_it_arrives` |
| Do not send again after 410 or 413 | `events-webhook: an_event_that_cannot_arrive_is_given_up` |
| Say in `lastError` only one of the fixed words | `events-webhook: an_event_is_sent_again_until_it_arrives`, `events-webhook: an_event_that_cannot_arrive_is_given_up` |
| Do not grant a subscription without an end unless the client asked for one | `events-webhook: the_time_always_has_an_end` |
| Keep subscriptions with a long time or without an end over a restart | Does not apply. An hour is the longest time, which the specification counts as short |
| Publish the key of a server's own signature at an origin that the client knows | Does not apply. The server signs only with the client's secret |

## Server Cards

From [ext-server-card](https://github.com/modelcontextprotocol/ext-server-card), commit
`28db12c9b4a379489d46e49bf1bd4a991f05c9b7`, and the
[AI Catalog specification](https://github.com/Agent-Card/ai-catalog) that it builds on.

| Rule | Test, or why it does not apply |
|---|---|
| `$schema` has the published form | `server-card: the_card_says_what_the_server_says` |
| The card and the catalog hold nothing private | `server-card: the_card_says_what_the_server_says`, `server-card: the_catalog_leads_to_the_card`. They hold only what `server/discover` says, and the public address |
| A web page of any origin can read them | `http: any_web_page_can_read_a_document` |
| They are served over HTTPS | The proxy does that. `http: an_address_that_would_be_misread_is_refused` shows that the public address has to say so |
| The entry in the catalog has an identifier, the type of a card, and either an address or the card | `server-card: the_catalog_leads_to_the_card` |
| The identifier is unique in the catalog | Does not apply. There is one entry |
| The catalog is valid JSON and names the version of its specification | `server-card: the_catalog_leads_to_the_card` |
| The rules for signatures, trust, and nested catalogs | Do not apply. The catalog has none of these |

## Known gaps

None. Where the server does less than a specification allows, without breaking a rule, the
[design](design.md) says so.
