---
id: 4aa9ed13-5809-4216-a8c8-7bb130b4a90f
type: procedural
created: '2026-12-29T17:28:45Z'
modified: '2027-01-01T05:40:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to check who calls"
description: "Accept only callers with a token for this server."
tags:
  - how-to
  - mcp
  - check-callers
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /how-to/let-programs-in.md
  - type: relates-to
    target: /how-to/let-a-company-decide.md
  - type: relates-to
    target: /how-to/serve-over-http.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /reference/authorization.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to check who calls"
  entity_type: how-to-guide
---

# How to check who calls

Do this when only people and programs that you know may use the server. It then answers only requests with an access
token that your authorization server made for it. It gives out no tokens itself.

This page is about callers who sign in. For a job that has no user, also see
[Let a program in](let-programs-in.md). If a company's identity provider is to choose the people, also see
[Let a company decide](let-a-company-decide.md).

## Prerequisites

- The program `mcpref`, built with the feature `auth`, which also turns on `http`.
  [Serve clients over HTTP](serve-over-http.md#try-it-on-this-computer) says how to build it
- A proxy with HTTPS [in front of the server](serve-over-http.md#let-other-computers-use-it)
- `curl`
- An authorization server that:
  - signs its access tokens as JSON Web Tokens, with RS256, RS384, RS512, PS256, PS384, PS512, ES256, ES384, or EdDSA.
    A token that only the authorization server can read is refused
  - publishes its metadata and its keys over HTTPS, as RFC 8414 or OpenID Connect Discovery describes
  - puts the address of this server into `aud`, because clients ask for a token for that address
  - puts the scopes into `scope` or `scp`

## Turn it on

1. At the authorization server, register this server under its public address, such as
   `https://mcp.example.com/mcp`.
2. There, add a scope that every request needs, such as `mcp:read`, and one for tools that change something, such as
   `mcp:write`.
3. Start the server with that address and the address of the issuer. Give both exactly as the tokens have
   them, to the last slash:

   ```bash
   mcpref http --listen 0.0.0.0:8080 --public-url https://mcp.example.com/mcp \
     --issuer https://login.example.com --scope mcp:read
   ```

   <!-- only: input -->
   The feature `input` also needs `--state-key-file`, as
   [Serve clients over HTTP](serve-over-http.md#try-it-on-this-computer) explains.
   <!-- end: input -->
4. Check that a request without a token is refused. This prints `401`:

   ```bash
   curl --silent --output /dev/null --write-out '%{http_code}\n' --request POST \
     --header 'Host: mcp.example.com' http://127.0.0.1:8080/mcp
   ```

5. Let your proxy pass on the path `/.well-known/oauth-protected-resource/mcp` too. The client finds the
   authorization server there.
6. Give your client the public address. It gets a token from your authorization server, and the server then answers it.

[Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md#a-token-proves-who-calls) says how the server
checks a token.

## Choose the scopes

1. Name the scope that every request needs with `--scope`. Without that option, any token for this server is enough.
2. If the scope for changes is not `mcp:write`, name it with `--write-scope`. A call needs it for each tool that is not
   marked as only reading.
   <!-- only: tasks -->
   An answer to a question of a task needs the scope that the tool of the task needs.
   <!-- end: tasks -->
3. At the authorization server, give the scope for changes only to callers who may change something. It includes the
   other scope, so they need no second one.

A token that lacks a scope now gets the status 403 with the name of the scope, so that the client can ask for it.
[Command line](../reference/command-line.md) describes these options.
[Authorization](../reference/authorization.md) lists the rules for a token, and each refusal.

## If the issuer has a private certificate

Do this if the certificate of the issuer does not come from an authority that Mozilla trusts.

1. Put the certificate authorities of your company into a PEM file, such as `company.pem`.
2. [Build the image](serve-over-http.md#run-it-in-a-container) with the features `http` and `auth`.
3. Start the server with that file:

   ```bash
   docker run --rm --read-only --cap-drop ALL --security-opt no-new-privileges \
     --publish 127.0.0.1:8080:8080 --stop-timeout 30 --volume "$PWD/company.pem:/company.pem:ro" \
     mcpref http --listen 0.0.0.0:8080 --public-url https://mcp.example.com/mcp \
     --issuer https://login.internal.example --ca-file /company.pem
   ```

4. Call the server with a token. The log then has the event `keys_loaded`.

## If a token is refused

The client is told only that its token is not valid. The log says why.

1. Find the event `token_refused` in the [log](../reference/logs.md).
2. Look up its `subject` here, and correct what the table names:

   | Subject | Check |
   |---|---|
   | `form` | The token is a signed JSON Web Token for access, and not one of another type, such as a grant. Its signature is one of those in [Prerequisites](#prerequisites) |
   | `issuer` | `--issuer` is exactly what the token has in `iss` |
   | `audience` | `aud` holds the public address. If your authorization server uses another name, give it with `--audience` |
   | `signature` | The key that signed the token is among those that the issuer publishes now |
   | `time` | The token has not expired, and both clocks are right. They may differ by 30 seconds |
   | `caller` | `sub` holds the user, or `client_id` the program, with at most 255 bytes |
   | `scope` | The token has the scope that the request needs |
   | `unreachable` | The server can reach the issuer. The metadata has to name exactly the address in `--issuer`, and an `https` address for the keys. The client got the status 503 |

3. Call the server again. It now answers.
