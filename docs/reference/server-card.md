---
id: 97325ed4-2753-4d0b-a975-af87a3ccef81
type: semantic
created: '2026-12-30T04:09:07Z'
modified: '2026-12-30T04:12:14Z'
namespace: reference/mcp-server
diataxis_type: reference
title: "Server card"
description: "What a client can read before it connects, with the card of this server."
tags:
  - reference
  - mcp
  - server-card
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T04:09:07Z'
  recordedAt: '2026-12-30T04:09:07Z'
relationships:
  - type: relates-to
    target: /reference/errors.md
  - type: relates-to
    target: /how-to/publish-a-card.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "Server card"
  entity_type: reference-document
---

# Server card

The server card is a public JSON document that says who the server is and where to connect. A second document, the AI Catalog,
says where the card is. The server serves both over HTTP with the feature `server-card`, and needs `--public-url` for them.

The card lists no tools, resources, or prompts, because the specification of server cards leaves them out.

| Document | Path on this server | Public address, with `--public-url https://mcp.example.com/mcp` |
|---|---|---|
| Card | `/mcp/server-card` | `https://mcp.example.com/mcp/server-card` |
| Catalog | `/.well-known/ai-catalog.json` | `https://mcp.example.com/.well-known/ai-catalog.json` |

## The card

This is the card of this server, started with that address. The server sends it on one line:

```json
{
  "$schema": "https://static.modelcontextprotocol.io/schemas/v1/server-card.schema.json",
  "name": "com.example/mcpref",
  "version": "0.1.0",
  "description": "A server made from the MCP reference template",
  "remotes": [
    {
      "type": "streamable-http",
      "url": "https://mcp.example.com/mcp",
      "supportedProtocolVersions": ["2026-07-28"]
    }
  ]
}
```

Every field is always present:

| Field | Type | Rules | Value comes from |
|---|---|---|---|
| `$schema` | Text | Fixed | The published schema of version 1 |
| `name` | Text | 3 to 200 characters, with one `/` | `NAMESPACE` and `NAME` in `crates/mcpref-server/src/about.rs` |
| `version` | Text | 1 to 255 characters | `version` in the main `Cargo.toml` |
| `description` | Text | 1 to 100 characters | `DESCRIPTION` in `crates/mcpref-server/src/about.rs` |
| `remotes` | List | One entry | The next three rows |
| `remotes[0].type` | Text | Fixed | The only HTTP transport of the server |
| `remotes[0].url` | Text | `https`, or `http` on this computer | `--public-url` |
| `remotes[0].supportedProtocolVersions` | List of texts | Fixed | The versions that `server/discover` gives |

`name`, `version`, and `description` are the same as in `server/discover`.

The schema has more fields, which this server does not give: `title`, `icons`, `websiteUrl`, `repository`, and `_meta`, and in
an entry of `remotes` also `headers`, `variables`, and `extensionsInfo`.

## The catalog

This is the catalog of the same server:

```json
{
  "specVersion": "0.9",
  "entries": [
    {
      "identifier": "urn:air:example.com:mcpref:mcp",
      "type": "application/mcp-server-card+json",
      "url": "https://mcp.example.com/mcp/server-card"
    }
  ]
}
```

Every field is always present:

| Field | Type | Rules | Value comes from |
|---|---|---|---|
| `specVersion` | Text | Fixed | The version of the AI Catalog specification |
| `entries` | List | One entry | The next three rows |
| `entries[0].identifier` | Text | `urn:air:DOMAIN:NAME:mcp` | `NAMESPACE`, as a domain in the usual order, and `NAME` |
| `entries[0].type` | Text | Fixed | The media type of a card |
| `entries[0].url` | Text | Ends with `/server-card` | `--public-url` |

## Answers

Both documents are read with `GET` or `HEAD`, and need no token.

| Header | Card | Catalog |
|---|---|---|
| `content-type` | `application/mcp-server-card+json` | `application/ai-catalog+json` |
| `cache-control` | `public, max-age=3600` | The same |
| `etag` | Changes with the content | The same |
| `access-control-allow-origin` | `*` | The same |

| Status | Case |
|---|---|
| 200 | The document follows |
| 304 | The request has `if-none-match` with the current `etag` |
| 400 | The request names no host |
| 403 | The request names a host that the server does not know |
| 405 | The method is neither `GET` nor `HEAD`, nor the `OPTIONS` of a web page |

Without `--public-url`, the server stops with [`public-url-missing`](errors.md#public-url-missing).

## Related pages

- [How to tell clients about the server before they connect](../how-to/publish-a-card.md)
- [Command line](command-line.md), for `--public-url`
- [Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md#it-does-not-open-by-accident), for the
  reasons why the card is public
- The specifications of [server cards](https://github.com/modelcontextprotocol/ext-server-card) and of the
  [AI Catalog](https://github.com/Agent-Card/ai-catalog)
