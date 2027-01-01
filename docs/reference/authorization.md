---
id: 0f23e9a6-a99d-481b-ab09-bdabdd792804
type: semantic
created: '2027-01-01T05:24:02Z'
modified: '2027-01-01T05:24:02Z'
namespace: reference/mcp-server
diataxis_type: reference
title: "Authorization"
description: "The options, the rules for a token, the scopes, the metadata, and each refusal of the feature auth."
tags:
  - reference
  - mcp
  - authorization
  - oauth
temporal:
  '@type': TemporalMetadata
  validFrom: '2027-01-01T05:24:02Z'
  recordedAt: '2027-01-01T05:24:02Z'
relationships:
  - type: relates-to
    target: /how-to/check-callers.md
  - type: relates-to
    target: /how-to/let-programs-in.md
  - type: relates-to
    target: /how-to/let-a-company-decide.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /reference/errors.md
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /reference/tools.md
  - type: relates-to
    target: /reference/tasks.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "Authorization"
  entity_type: reference-document
---

# Authorization

The feature `auth` checks the access token of each request to `/mcp` over the transport `http`. The server only
accepts tokens. It gives none out, passes none on, and logs none.

Guides: [Check who calls](../how-to/check-callers.md), [Let a program in](../how-to/let-programs-in.md), and
[Let a company decide](../how-to/let-a-company-decide.md).
[Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md#a-token-proves-who-calls)
holds the reasons.

## Synopsis

```text
mcpref http --public-url URL --issuer URL [--issuer URL]... [--audience TEXT] [--scope SCOPE]
            [--write-scope SCOPE] [--client-credentials] [--enterprise-managed] [--ca-file PATH]
```

## Options

The options belong to the transport `http`. None of them has an environment variable.

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--issuer URL` | None | Needs `--public-url`. Can be repeated. An `https` address with a host, or an `http` address of this computer. No `?`, `#`, or `@` | An authorization server whose tokens count. With one issuer or more, authorization is on |
| `--audience TEXT` | The value of `--public-url` | Needs `--issuer` | The name of this server in the claim `aud` |
| `--scope SCOPE` | None | Needs `--issuer`. One [scope](#scopes) | The scope that every request needs. Without it, any token for this server is enough |
| `--write-scope SCOPE` | `mcp:write` | Needs `--issuer`. One [scope](#scopes) | The scope that a request that may change something needs. It includes the scope of `--scope` |
| `--client-credentials` | Off | Needs `--issuer` | List the extension `io.modelcontextprotocol/oauth-client-credentials` in `server/discover` |
| `--enterprise-managed` | Off | Needs `--issuer` | List the extension `io.modelcontextprotocol/enterprise-managed-authorization` in `server/discover` |

The last two change only what clients are told. Neither extension has methods, and the server checks each token in
the same way with them and without them.

These options of other features also count:

| Option | Default | Effect here |
|---|---|---|
| `--public-url URL` | None | The address that tokens are made for. `resource` in the [metadata](#metadata-of-the-server) and the default of `--audience` repeat it to the letter |
| `--allow-no-authorization` | Off | No effect with `--issuer`. See [Without an issuer](#without-an-issuer) |
<!-- only: https -->
| `--ca-file PATH` | None | Also trust the certificate authorities in this file for requests to an issuer |
<!-- end: https -->

[Command line](command-line.md) describes them.

## Requests that are checked

| Path | Checked |
|---|---|
| `/mcp` | Yes, before any feature sees the request |
| `/.well-known/oauth-protected-resource`, and every path below it | No |
| `/livez`, `/readyz` | No |

No feature gets the token or a header of the request.

## Tokens

A token is a signed JSON Web Token in the header `Authorization`, as `Bearer TOKEN`. The word `Bearer` can be in
any case. The token holds only letters, digits, and `-`, `.`, `_`, `~`, `+`, `/`, `=`. A request has one such
header.

### Header of a token

| Field | Required | Rules |
|---|---|---|
| `typ` | No | Absent, `JWT`, `at+jwt`, or `application/at+jwt`, in any case. A token of another type is refused |
| `alg` | Yes | `RS256`, `RS384`, `RS512`, `PS256`, `PS384`, `PS512`, `ES256`, `ES384`, or `EdDSA`. Any other one is refused, such as one that signs with a shared secret |
| `kid` | No | The key of the issuer that signed the token. Without it, the issuer has exactly one key that fits |

### Claims of a token

| Claim | Required | Rules |
|---|---|---|
| `iss` | Yes | Exactly the value of one `--issuer` |
| `aud` | Yes | Holds the value of `--audience`. Without that option, it holds the value of `--public-url` |
| `exp` | Yes | Not in the past |
| `nbf` | No | Not in the future |
| `sub` | One of `sub`, `client_id`, and `azp` | The user |
| `client_id`, or `azp` | One of `sub`, `client_id`, and `azp` | The program. `client_id` wins over `azp` |
| `scope`, or `scp` | Only when the request needs a scope | Scopes, as one text with a space between them, or as a list. Both claims count |

The clocks of the issuer and of the server may differ by 30 seconds, for `exp` and for `nbf`.

### Name of the caller

| Token | Name |
|---|---|
| Has a `sub` that is not the program | `ISSUER user SUB`, such as `https://login.example.com user ana` |
| Has no `sub`, or a `sub` that repeats the program | `ISSUER client PROGRAM`, such as `https://login.example.com client nightly-report` |

`SUB` or `PROGRAM` has 1 to 255 bytes. A token without a name, or with a longer one, is refused.

<!-- only: tools -->
The name is the field `client` of the [audit log](logs.md#the-audit-log), with `client_verified` as true.
<!-- end: tools -->
<!-- only: tasks -->
A [task](tasks.md#who-can-use-a-task) belongs to the caller with this name.
<!-- end: tasks -->

## Keys of an issuer

The server reads the keys of an issuer when the first token that names it comes, and not at the start.

### Where the keys are

The server asks for the metadata of the issuer at these addresses, in this order, and takes the first that fits.
`ORIGIN` is the issuer without its path, and `PATH` is its path.

| Order | Address | When |
|---|---|---|
| 1 | `ORIGIN/.well-known/oauth-authorization-server` and then `PATH` | Always |
| 2 | `ORIGIN/.well-known/openid-configuration` and then `PATH` | Always |
| 3 | The issuer and then `/.well-known/openid-configuration` | The issuer has a path |

| Field of the metadata | Rules |
|---|---|
| `issuer` | Exactly the value of `--issuer` |
| `jwks_uri` | An `https` address, or an `http` address of this computer. The server reads the keys there |

Each request to an issuer has these limits:

| What | Limit |
|---|---|
| Time for one answer | 10 seconds |
| Size of one answer | 1 MiB |
| Status | 200. Any other one counts as no answer |
| Redirects | None is followed |
| Certificates | Those that Mozilla trusts, and those of `--ca-file` |
| Proxy | The one that the environment names, except for an address of this computer |

### How long keys count

| What | Time |
|---|---|
| Keys count as new | 1 hour. After that, the next token makes the server ask again |
| The last keys still count while the issuer cannot be reached | 24 hours |
| Shortest time between two requests for keys | 10 seconds |

A token that names a key that the server does not have makes it ask again, within these times. So a new key of the
issuer counts without a restart. One request at a time asks the issuer. The others wait, or go on with the last
keys if those hold the key.

### Which key fits a token

A key fits when all of these are true. If several keys fit a token without a `kid`, the token is refused.

| Field of the key | Rules |
|---|---|
| `use` | Absent, or `sig` |
| `kid` | The `kid` of the token, if the token has one |
| `alg` | Absent, or the `alg` of the token |
| `kty` and `crv` | RSA for `RS256` to `PS512`. Elliptic curve P-256 for `ES256`, and P-384 for `ES384`. An octet key pair for `EdDSA` |

A key of a kind that the server does not know is passed over, and the other keys still count.

## Scopes

A scope is one word of visible ASCII characters, without a space, `"`, or `\`.

| Request | Scope that it needs |
|---|---|
<!-- only: tools -->
| `tools/call` of a [tool](tools.md#annotations) that is marked as only reading | The scope of `--scope`. None without that option |
| `tools/call` of any other tool, or of a name that is not a tool | The scope of `--write-scope` |
<!-- end: tools -->
<!-- only: tasks -->
| `tasks/update` for a [task](tasks.md) whose tool may change something | The scope of `--write-scope` |
<!-- end: tasks -->
| Every other request | The scope of `--scope`. None without that option |

A token with the scope of `--write-scope` passes each check. No other scope exists.

The header `Mcp-Method` of the request says which method it is, and the header `Mcp-Name` which tool or task.

## Metadata of the server

With authorization on, the server answers `GET /.well-known/oauth-protected-resource`, and the same for every path
below it, with one JSON document. No token is needed. The checks of the host and of the origin apply.

| Field | Value |
|---|---|
| `resource` | The value of `--public-url` |
| `authorization_servers` | The value of each `--issuer` |
| `bearer_methods_supported` | `["header"]` |
| `scopes_supported` | The scope of `--scope`, as a list of one. Absent without that option. The scope of `--write-scope` is never listed |

The `Content-Type` is `application/json`.

## Refusals

A refusal has a status, at most one header `WWW-Authenticate`, and no body. Web pages that are allowed can read
the header.

| Case | Status | `error` in `WWW-Authenticate` | `subject` of `token_refused` |
|---|---|---|---|
| No header `Authorization` | 401 | None | No such event |
| The header is not `Bearer TOKEN`, the token holds another character, or there are two headers | 400 | `invalid_request` | No such event |
| The token is not a signed token of a kind that counts | 401 | `invalid_token` | `form` |
| No `--issuer` is the `iss` of the token, or the token has none | 401 | `invalid_token` | `issuer` |
| The issuer has no key that fits, or the signature is wrong | 401 | `invalid_token` | `signature` |
| `aud` is missing, or does not hold the name of this server | 401 | `invalid_token` | `audience` |
| `exp` is missing or in the past, or `nbf` is in the future | 401 | `invalid_token` | `time` |
| The token names no caller, or the name is longer than 255 bytes | 401 | `invalid_token` | `caller` |
| The token lacks the scope that the request needs | 403 | `insufficient_scope` | `scope` |
| The keys of the issuer cannot be read, and the server has no key for the token | 503 | No header | `unreachable` |
| The check itself fails | 500 | No header | No such event |

The header has this form. `error` and `scope` are there only when they have a value:

```text
WWW-Authenticate: Bearer resource_metadata="URL", error="ERROR", scope="SCOPE"
```

| Part | Value |
|---|---|
| `resource_metadata` | The scheme and host of `--public-url`, then `/.well-known/oauth-protected-resource`, then the path of `--public-url` without a slash at its end. For `https://mcp.example.com/mcp` it is `https://mcp.example.com/.well-known/oauth-protected-resource/mcp` |
| `error` | The value in the table above. It is the same for every token that does not count, whatever the reason |
| `scope` | The [scope that the request needs](#scopes). Absent when it needs none |

## Log

| Event | Level | When |
|---|---|---|
| `token_refused` | `info` | A token does not count. `subject` is one word from the table of [refusals](#refusals) |
| `keys_loaded` | `info` | The server read the keys of an issuer. `count` is how many |
| `keys_unavailable` | `warn` | The metadata or the keys of an issuer cannot be read |
| `http_refused` | `info` | Each refusal, with its `status` |

The log never holds a token, a claim, a key, or the name of a caller. [Logs](logs.md) describes the fields.

## Without an issuer

Without `--issuer`, authorization is off:

- The server checks no token and does not answer at `/.well-known/oauth-protected-resource`.
- A caller is who its client says it is, and nothing proves that.
- If other computers can reach the server, because of `--listen`, `--public-url`, or `--allow-host`, it does not
  start, with the error [`authorization-missing`](errors.md#authorization-missing). `--allow-no-authorization`
  accepts that anyone who reaches the server can use it, and lets it start.

## Errors at the start

| Case | Error | Exit code |
|---|---|---|
| `--issuer` without `--public-url` | [`usage-invalid`](errors.md#usage-invalid) | 2 |
| `--audience`, `--scope`, `--write-scope`, `--client-credentials`, or `--enterprise-managed` without `--issuer` | [`usage-invalid`](errors.md#usage-invalid) | 2 |
| An issuer or a scope that breaks its rules | [`usage-invalid`](errors.md#usage-invalid) | 2 |
<!-- only: https -->
| The file of `--ca-file` cannot be read, or holds something that is not a valid certificate | [`certificates-invalid`](errors.md#certificates-invalid) | 4 |
<!-- end: https -->
| Other computers can reach the server, and there is no `--issuer` and no `--allow-no-authorization` | [`authorization-missing`](errors.md#authorization-missing) | 2 |
| Other computers can reach the server, `--public-url` is not `https`, and there is no `--allow-plain-http` | [`https-missing`](errors.md#https-missing) | 2 |

An issuer that cannot be reached does not stop the start. The first token then gets the status 503.

## Examples

A request without a token, to a server that was started with `--public-url https://mcp.example.com/mcp` and
`--scope mcp:read`:

```text
HTTP/1.1 401 Unauthorized
WWW-Authenticate: Bearer resource_metadata="https://mcp.example.com/.well-known/oauth-protected-resource/mcp", scope="mcp:read"
```

The metadata of that server, with `--issuer https://login.example.com`:

```json
{
  "resource": "https://mcp.example.com/mcp",
  "authorization_servers": ["https://login.example.com"],
  "bearer_methods_supported": ["header"],
  "scopes_supported": ["mcp:read"]
}
```
