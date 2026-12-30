---
id: 879cb557-f388-4d5a-b32e-126011e786f3
type: procedural
created: '2026-12-29T22:38:56Z'
modified: '2026-12-30T04:12:14Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to tell clients about the server before they connect"
description: "Let clients find the server before they connect."
tags:
  - how-to
  - mcp
  - publish-a-card
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /how-to/serve-over-http.md
  - type: relates-to
    target: /reference/errors.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
  - type: relates-to
    target: /reference/server-card.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to tell clients about the server before they connect"
  entity_type: how-to-guide
---

# How to tell clients about the server before they connect

Do this when clients are to find the server from the name of its host. A server card says who the server is, where to
connect, and which version of the protocol it speaks. An AI Catalog says where the card is.

## Prerequisites

- This project with the feature `server-card`, and a terminal in its root folder
- Rust, as [CONTRIBUTING.md](../../CONTRIBUTING.md) lists it, and `curl`
- The address that clients use
<!-- only: input -->
- With the feature `input`, a key. [Serve clients over HTTP](serve-over-http.md#try-it-on-this-computer) says how to make
  and use one
<!-- end: input -->

## Publish the card

1. In `crates/mcpref-server/src/about.rs`, change the name and the description. Put nothing private there, because
   everyone can read the card.
2. In the main `Cargo.toml`, change the version. The card has the same values that the server gives to every client that
   connects, so you write nothing else for it.
3. Start the server with the address that clients use:

   ```bash
   cargo run --features server-card -- http --public-url http://localhost:8080/mcp
   ```

   Without the address, the server stops with the problem
   [`public-url-missing`](../reference/errors.md#public-url-missing).
4. Read the catalog and the card:

   ```bash
   curl --fail http://localhost:8080/.well-known/ai-catalog.json
   curl --fail http://localhost:8080/mcp/server-card
   ```

   Both commands print JSON. The card shows your description and the address from `--public-url`.
5. In [Server card](../reference/server-card.md), change the values that the page shows to your new name, description, and
   version. `just check` fails while the page and the server differ.

[Command line](../reference/command-line.md) describes the options.

## Behind a proxy

1. Let the proxy pass on two paths:

   | Public address | Path of the server |
   |---|---|
   | The address in `--public-url`, with `/server-card` after it | `/mcp/server-card` |
   | `/.well-known/ai-catalog.json` on the same host | The same |

2. If the host has several servers, publish one catalog that names all of their cards, and do not pass on the
   second path. The server lists only itself.
3. If it matters to you how often the two are read, limit it in the proxy. The server does not.
4. Read both at their public addresses. Clients can now find the server.

## Who can read them

Everyone can read both, from any web page and without a token, even if the rest of the server needs one.
[Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md#it-does-not-open-by-accident) says what else is
open.

After a change, allow an hour: a reader may keep each one that long before it asks again.
