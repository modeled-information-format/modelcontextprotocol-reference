---
id: a349e0f9-d1a1-4179-979d-3f01d6f8b405
type: procedural
created: '2026-12-29T17:28:46Z'
modified: '2027-01-01T05:40:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to let a program in without a user"
description: "Accept a job that runs with no user."
tags:
  - how-to
  - mcp
  - let-programs-in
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
    target: /reference/logs.md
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
  name: "How to let a program in without a user"
  entity_type: how-to-guide
---

# How to let a program in without a user

Do this for a program that has nobody who can sign in, such as a job that runs at night. With
[OAuth Client Credentials](https://modelcontextprotocol.io/extensions/auth/oauth-client-credentials), it gets a
token for itself.

## Prerequisites

- A server that already [checks who calls](check-callers.md)
- The right to register clients at your authorization server, which has to support the grant `client_credentials`
- A program with an MCP library that supports OAuth Client Credentials

## Let the program in

1. At the authorization server, register the program as a client that may use the grant `client_credentials`.
2. Let it prove who it is with a key of its own (`private_key_jwt`), or with a secret if that is not possible.
3. Allow it only the scopes that it needs. Leave out the scope for writing if it only reads.
4. Add `--client-credentials` to the options of the server. This lists the extension in `server/discover`, so
   that clients know:

   ```bash
   mcpref http --listen 0.0.0.0:8080 --public-url https://mcp.example.com/mcp \
     --issuer https://login.example.com --client-credentials
   ```

5. Give the program the public address of the server and its credentials. Its MCP library asks for the token.
6. Run the program. The server now answers it. If it does not,
   [find out why the token is refused](check-callers.md#if-a-token-is-refused).

Leaving out `--client-credentials` keeps no program out: it changes only what clients are told. To keep a program out,
let the authorization server give it no token. [Command line](../reference/command-line.md) describes the option.
[Authorization](../reference/authorization.md) lists the rules for a token, and each refusal.

## Who is the caller?

The server names the program as the caller, and not a person. Use this table to recognize it:

| Token of | Caller, as the audit log shows it |
|---|---|
| The user `ana` | `https://login.example.com user ana` |
| The program `nightly-report` | `https://login.example.com client nightly-report` |

If your authorization server gives a program a `sub` that is not its `client_id`, the program looks like a user
with that name.

<!-- only: tools -->
The name is in the field `client` of the [audit log](../reference/logs.md#the-audit-log).
<!-- end: tools -->
[Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md#a-token-proves-who-calls) says how the server
knows its callers.
