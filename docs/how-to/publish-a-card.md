---
diataxis_type: how-to
---

# Tell clients about the server before they connect

A server card says who the server is, where to connect, and which version of the protocol it speaks. An AI
Catalog says where the card is, so that a client can find the server from the name of its host. This needs the
feature `server-card`.

1. Start the server with the address that clients use:

   ```bash
   cargo run --features server-card -- http --public-url http://localhost:8080/mcp
   ```

   Without the address the server does not start, because it cannot find it out by itself.
   <!-- only: input -->
   With the feature `input` it also needs a key. See [Serve clients over HTTP](serve-over-http.md).
   <!-- end: input -->
2. Read both:

   ```bash
   curl --fail http://localhost:8080/.well-known/ai-catalog.json
   curl --fail http://localhost:8080/mcp/server-card
   ```

You write nothing for the card. It has the name, version, and description that the server gives to every client
that connects. Change the name and the description in `crates/mcpref-server/src/about.rs`, and the version in the main
`Cargo.toml`.

## Behind a proxy

Let the proxy pass on two paths:

| Public address | Path of the server |
|---|---|
| The address in `--public-url`, with `/server-card` after it | `/mcp/server-card` |
| `/.well-known/ai-catalog.json` on the same host | The same |

If the host has several servers, publish one catalog that names all of their cards, and do not pass on the
second path. The server lists only itself.

## Who can read them

Everyone, from any web page and without a token, even if the rest of the server needs one. That is their
purpose, so put nothing private in the description.

A reader may keep each one for an hour, and then ask whether it changed. The server does not limit how often it
is asked. If that matters to you, limit it in the proxy.
