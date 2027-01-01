---
id: 6f8acb28-6cde-40ea-aeb6-e2251e026228
type: procedural
created: '2026-12-29T17:28:46Z'
modified: '2027-01-01T05:40:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to let a company decide who may call"
description: "Accept the people that a company's identity provider allows."
tags:
  - how-to
  - mcp
  - let-a-company-decide
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /how-to/check-callers.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
  - type: relates-to
    target: /reference/authorization.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to let a company decide who may call"
  entity_type: how-to-guide
---

# How to let a company decide who may call

Do this when the identity provider of a company is to decide which of its people may use this server. With
[Enterprise-Managed Authorization](https://modelcontextprotocol.io/extensions/auth/enterprise-managed-authorization),
they sign in once, and are not asked again for each server.

## Prerequisites

- A server that already [checks who calls](check-callers.md)
- An authorization server that accepts grants of the type ID-JAG. The extension's page lists some. Its
  metadata has to hold `urn:ietf:params:oauth:grant-profile:id-jag` in `authorization_grant_profiles_supported`
- The right to change the settings of that authorization server and of the company's identity provider
- A client that supports Enterprise-Managed Authorization

## Let the company decide

1. In the authorization server, trust the company's identity provider.
2. In the identity provider, let the client ask for grants for that authorization server.
3. There, choose the people who may use this server.
4. In the authorization server, let tokens expire soon. When the company takes a person's access away, a token that was
   already made counts until it expires.
5. Add `--enterprise-managed` to the options of the server. This lists the extension in `server/discover`, so
   that clients know:

   ```bash
   mcpref http --listen 0.0.0.0:8080 --public-url https://mcp.example.com/mcp \
     --issuer https://login.example.com --enterprise-managed
   ```

   `--issuer` names the authorization server and not the identity provider.
6. Let one of the chosen people connect with the client. The server now answers. They sign in only at the
   company's identity provider.

If a token is refused, [find the reason in the log](check-callers.md#if-a-token-is-refused). The reason `form` can mean
that the client sent the grant itself, and not an access token.

[Command line](../reference/command-line.md) describes the options.
[Authorization](../reference/authorization.md) lists the rules for a token, and each refusal.
[Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md#a-token-proves-who-calls) says how the server
checks a token.
