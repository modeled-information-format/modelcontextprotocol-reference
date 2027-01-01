---
id: bff96fc6-89b3-4b9e-a60d-32ef38ec2e14
type: semantic
created: '2027-01-01T05:21:05Z'
modified: '2027-01-01T05:40:00Z'
namespace: reference/mcp-server
diataxis_type: reference
title: "HTTP"
description: "Every path, header, status, check, and limit of the transport http."
tags:
  - reference
  - mcp
  - http
  - transport
temporal:
  '@type': TemporalMetadata
  validFrom: '2027-01-01T05:21:05Z'
  recordedAt: '2027-01-01T05:21:05Z'
relationships:
  - type: relates-to
    target: /how-to/serve-over-http.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /reference/errors.md
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /reference/authorization.md
  - type: relates-to
    target: /reference/server-card.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "HTTP"
  entity_type: reference-document
---

# HTTP

The feature `http` adds the transport `http`. It serves many clients with revision 2026-07-28 of Streamable
HTTP, at one address, until the program is told to stop.

Guide: [Serve clients over HTTP](../how-to/serve-over-http.md).
[Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md#it-does-not-open-by-accident)
holds the reasons for the checks.

## Synopsis

```text
mcpref http [--listen ADDRESS] [--public-url URL] [--allow-host HOST]... [--allow-origin ORIGIN]...
            [--allow-no-authorization] [--allow-plain-http]
```

## Options

[Command line](command-line.md#http) gives the default, the rules, and the meaning of each option. This table
says what each option changes on this page. None of them has an environment variable.

| Option | Default | Changes |
|---|---|---|
| `--listen ADDRESS` | `127.0.0.1:8080` | The address of every path. Whether the server [is open](#a-server-that-others-can-reach) |
| `--public-url URL` | None | The [hosts](#the-host) that are allowed. Whether the server is open, and whether a proxy is said to encrypt |
| `--allow-host HOST` | None | The [hosts](#the-host) that are allowed. Whether the server is open |
| `--allow-origin ORIGIN` | None | The [origins](#the-origin) that are allowed |
| `--allow-no-authorization` | Off | Accepts an open server without authorization |
| `--allow-plain-http` | Off | Accepts an open server without an `https` address |

### Forms of the values

| Value | Rules |
|---|---|
| `ADDRESS` | An IP address and a port. Port 0 stands for any free one, which the event `http_listening` names |
| `URL` | Starts with `http://` or `https://`, in lower case. Has a host. No user, query, fragment, quotation mark, backslash, or braces. `http` only with `localhost` or a local IP address as the host |
| `HOST` | Letters, digits, and `-`, `_`, `.`, `:`, `[`, `]`. With or without a port. Without a port, every port is allowed |
| `ORIGIN` | `http://` or `https://`, then a host, with or without a port. No path, and no `/` at the end. Without a port, the port is 80 or 443 |

## Encryption

The server has no HTTPS of its own. It speaks HTTP/1 without encryption. An `https` address in `--public-url`
says that a proxy in front of the server encrypts the requests. The server cannot check that.

## A server that others can reach

The server is open if one of these is true:

- the IP address of `--listen` is not local
- the host of `--public-url` is neither `localhost` nor a local IP address
- a host of `--allow-host` is neither `localhost` nor a local IP address

An open server starts only with both of these decisions. Authorization is checked first:

| Decision | Made by | Problem without it |
|---|---|---|
| Who may use the server | `--allow-no-authorization` | [`authorization-missing`](errors.md#authorization-missing) |
| Whether requests are encrypted | `--public-url` with `https`, or `--allow-plain-http` | [`https-missing`](errors.md#https-missing) |

A server that is not open needs neither.

<!-- only: auth -->
Authorization, which `--issuer` turns on, also decides who may use the server. `--allow-no-authorization` is then
not needed. [Authorization](authorization.md) describes it.
<!-- end: auth -->

## Paths

| Path | Methods | Checks the `Origin` | Checks the `Host` | Present |
|---|---|---|---|---|
| [`/mcp`](#mcp) | `POST` | Yes | Yes | Always |
| [`/livez`](#health-checks) | `GET` | Yes | No | Always |
| [`/readyz`](#health-checks) | `GET` | Yes | No | Always |
<!-- only: auth -->
| [`/.well-known/oauth-protected-resource`](#protected-resource-metadata), and every path below it | `GET` | Yes | Yes | With authorization on |
<!-- end: auth -->
<!-- only: server-card -->
| [`/mcp/server-card`](#public-documents) | `GET` | No | Yes | With the feature `server-card` |
| [`/.well-known/ai-catalog.json`](#public-documents) | `GET` | No | Yes | With the feature `server-card` |
<!-- end: server-card -->
| Every other path | Any | Yes | Yes | Answers 404 |

The checks come in this order: the origin, then the host, then the protocol. The first one that fails answers.
A request of a browser that asks for permission first, with `OPTIONS`, gets the same check of its origin.

<!-- only: auth -->
With authorization on, only `/mcp` needs a token. The token is checked after the host, and before the protocol.
<!-- end: auth -->

## The origin

A request can have the header `Origin`. Each `Origin` that it has must be allowed, or the answer is 403.
A request without one passes.

| Allowed origin | When |
|---|---|
| Each value of `--allow-origin` | Always |
| `http://` and the address on which the server listens, with its port, such as `http://127.0.0.1:8080` | The address is local |

Two origins are the same if the scheme, the host in lower case, and the port are the same. `null` is never
allowed. `http://localhost:8080` is not the origin of a server on `127.0.0.1:8080`.

For a request with an allowed origin, the answer tells the browser so:

| Header of the answer | Value |
|---|---|
| `Access-Control-Allow-Origin` | The origin of the request |
| `Access-Control-Allow-Methods` | `GET` and `POST` |
| `Access-Control-Allow-Headers` | The headers that the browser asked for |
| `Access-Control-Expose-Headers` | `WWW-Authenticate` |

## The host

A request has exactly one header `Host`, and it names an allowed host.

| Allowed host | Port |
|---|---|
| `localhost`, `127.0.0.1`, `[::1]` | Any |
| The IP address of `--listen`, if it is local, such as `127.0.0.2` | Any |
| Each value of `--allow-host` | The one that the value names. Any, if it names none |
| The host of `--public-url` | The one that the address names. Any, if it names none, or the usual one: 443 for `https`, 80 for `http` |

Upper and lower case are the same.

| Status | When |
|---|---|
| 400 | The request has no `Host` |
| 403 | The `Host` is not allowed, cannot be read, or is there twice |

## `/mcp`

### Request

```text
POST /mcp HTTP/1.1
Host: localhost
Content-Type: application/json
Accept: application/json, text/event-stream
MCP-Protocol-Version: 2026-07-28
Mcp-Method: tools/call
Mcp-Name: mcpref_save_note

{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{…}}
```

The body is one JSON-RPC message. The `_meta` of its `params` holds
`io.modelcontextprotocol/protocolVersion`, `io.modelcontextprotocol/clientInfo`, and
`io.modelcontextprotocol/clientCapabilities`.

| Header | Value | If it is missing or wrong |
|---|---|---|
| `MCP-Protocol-Version` | `2026-07-28`, the same as in `_meta` | 400. See [The version of the protocol](#the-version-of-the-protocol) |
| `Mcp-Method` | The method of the message | 400 |
| `Mcp-Name` | What the request is about, such as the tool of `tools/call` or the task of `tasks/update`. Plain, or as `=?base64?`, Base64, and `?=`. At most once | 400, with the error code `-32020`, if the method needs it and it is missing, there twice, not readable, or not the name in the message |
| `Mcp-Param-NAME` | The value of the argument of a tool whose schema has `x-mcp-header` with `NAME`. Plain, or in Base64 as above. Upper and lower case in `NAME` are the same | 400, with the error code `-32020`, if it differs from the argument, or if one of the two is there without the other |
<!-- only: auth -->
| `Authorization` | A token, with authorization on. [Authorization](authorization.md) gives its rules | 401 or 403 |
<!-- end: auth -->

The server keeps no session. Each request stands alone, and no header names a session.

### The version of the protocol

The server speaks one version, `2026-07-28`.

| Request | Status | Error code in the answer |
|---|---|---|
| No header `MCP-Protocol-Version` | 400 | `-32020` |
| The header names another version than `_meta` does | 400 | `-32020` |
| The header is right, and the message has no `_meta` | 400 | `-32602` |
| The header and `_meta` both name an older version, such as `2025-11-25` | 400 | `-32022`. The `data` of the error has `supported`, with `["2026-07-28"]` |
| `initialize`, which an older client sends first | 400 | `-32022`, with `supported` as above |

### Error codes

The crate `rmcp` has a name for each error code on this page:

| Code | Name in `rmcp` | Status |
|---|---|---|
| `-32020` | `HEADER_MISMATCH` | 400 |
| `-32022` | `UNSUPPORTED_PROTOCOL_VERSION` | 400 |
| `-32601` | `METHOD_NOT_FOUND` | 404 |
| `-32602` | `INVALID_PARAMS` | 400 if the `_meta` of the request lacks a required field. Otherwise 200 |

### Answer

| Status | When | Body |
|---|---|---|
| 200 | A request was answered | The JSON-RPC answer, as `application/json`, or [a stream](#a-streamed-answer) |
| 202 | A notification was taken | Empty |
| 400 | A header is missing or wrong, as above. The body is not JSON, is a batch, or is an empty list | A JSON-RPC error, where the message can be read |
<!-- only: auth -->
| 401, 403 | The token is missing or does not count. The answer can have the header `WWW-Authenticate`. [Authorization](authorization.md) gives the cases | Empty |
<!-- end: auth -->
| 403 | The `Origin` or the `Host` is not allowed | One line of text |
| 404 | The server does not have the method, or the feature of the method is not built in | A JSON-RPC error with the code `-32601` |
| 405 | The method is not `POST`, such as `GET` or `DELETE` | One line of text. The answer has the header `Allow` with `POST` |
| 413 | The body has more than 4 MiB | One line of text |
<!-- only: auth -->
| 500 | The check of the token failed because of a fault in the program | Empty |
<!-- end: auth -->

A client that closes the connection cancels its request.

### A streamed answer

If the server sends a message before the result of a request, the whole answer is a stream. The messages of
`subscriptions/listen` are an example.

| Fact | Value |
|---|---|
| Status | 200 |
| Media type | `text/event-stream` |
| Content | Each message in the field `data` of one event, in the order in which the server sent them. The result comes last |
| Pause between two keep-alive messages | 15 seconds |
| Other headers | `Cache-Control` with `no-cache`, and `X-Accel-Buffering` with `no` |

## Health checks

| Path | Status | When |
|---|---|---|
| `/livez` | 200 | The program runs |
| `/readyz` | 200 | The server takes requests |
| `/readyz` | 503 | The server was told to stop. It takes no new connections, so only a connection that is open gets this answer |

Both answer any `Host`, need no token, and have an empty body. A request with an `Origin` that is not allowed
gets 403.

<!-- only: auth -->
## Protected Resource Metadata

With authorization on, `GET /.well-known/oauth-protected-resource`, and every path below it, answers 200 with
one JSON document as `application/json`. It needs no token. [Authorization](authorization.md) describes the
document.
<!-- end: auth -->

<!-- only: server-card -->
## Public documents

The feature `server-card` adds two documents, which [Server card](server-card.md) shows. With that feature,
`http` needs `--public-url`, and stops with [`public-url-missing`](errors.md#public-url-missing) without it.

Any web page may read a document, so the `Origin` is not checked. The `Host` is.

| Request | Status | Body |
|---|---|---|
| `GET` | 200 | The document |
| `GET` with `If-None-Match` that holds the `ETag` of the document, also after `W/`, or `*` | 304 | Empty |

| Header of the answer | Value |
|---|---|
| `Content-Type` | The media type of the document. Not in a 304 |
| `Cache-Control` | `public, max-age=3600` |
| `ETag` | A mark that changes with the text of the document |
| `Access-Control-Allow-Origin` | `*` |
| `Access-Control-Allow-Methods` | `GET` |
| `Access-Control-Allow-Headers` | `content-type,if-none-match` |
| `Access-Control-Expose-Headers` | `etag` |
<!-- end: server-card -->

## Limits

No option sets these limits.

| Limit | Value | When it is passed |
|---|---|---|
| Size of the body of a request | 4 MiB, which is 4,194,304 bytes | The answer is 413 |
| Time for a client to send the headers of a request | 30 seconds | The client is dropped |
| Time for a client to send the next part of the body | 30 seconds | The client is dropped |
| Time for running requests after the server is told to stop | 20 seconds | The server stops them, and the log gets `calls_unfinished` |
| Connections at once | No limit | Nothing. A proxy can limit them |
| Wait when the system has no room for another connection | 1 second | The server then tries again |

<!-- only: tools -->
`--max-calls` limits the tool calls that run at once.
<!-- end: tools -->
<!-- only: events -->
`--max-event-streams` limits the streams of events.
<!-- end: events -->
<!-- only: tasks -->
`--max-tasks` limits the tasks.
<!-- end: tasks -->
[Command line](command-line.md) describes them.

## Stopping

When the program gets an interrupt or terminate signal, the server does this, in this order:

| Step | Effect |
|---|---|
| It takes no more connections | A new client cannot connect. `/readyz` answers 503 on a connection that is open |
| It ends the subscriptions | Each one gets `notifications/cancelled`, and then its result |
| It waits for the other requests | At most 20 seconds |

The program then ends with the exit code 0.

## A shared transport

`http` is a shared transport: several copies of the program can serve one client in turn, so they need the
same keys. A feature asks this with `Transport::is_shared`.

<!-- only: stdio -->
The transport `stdio` is not shared.
<!-- end: stdio -->

<!-- only: input -->
The feature `input` needs `--state-key-file` with a shared transport, so that every copy has the same key.
Without it, the server stops with [`state-key-missing`](errors.md#state-key-missing).
<!-- end: input -->

<!-- only: content-oci -->
The feature `content-oci` refuses `--allow-runtime-mounts` with a shared transport, because a mount at run time
lives in one copy only. The server stops with [`runtime-mounts-refused`](errors.md#runtime-mounts-refused).
<!-- end: content-oci -->

## Events in the log

| Event | When |
|---|---|
| `http_listening` | The server takes connections. The event has the `port` |
| `http_refused` | A request got a status from 400 to 599. The event has the `status`, and no path, host, or header |
| `calls_unfinished` | Requests still ran 20 seconds after the server was told to stop |

[Logs](logs.md#events-of-the-log) describes each event.

## Problems that stop the server

| Problem | Exit code | When |
|---|---|---|
| [`usage-invalid`](errors.md#usage-invalid) | 2 | A value breaks [its form](#forms-of-the-values) |
| [`authorization-missing`](errors.md#authorization-missing) | 2 | The server [is open](#a-server-that-others-can-reach), and nothing decides who may use it |
| [`https-missing`](errors.md#https-missing) | 2 | The server is open, `--public-url` is not `https`, and `--allow-plain-http` is not given |
| [`address-unusable`](errors.md#address-unusable) | 5 | The server cannot listen on the address of `--listen` |
<!-- only: server-card -->
| [`public-url-missing`](errors.md#public-url-missing) | 2 | The feature `server-card` is built in, and `--public-url` is not given |
<!-- end: server-card -->
<!-- only: input -->
| [`state-key-missing`](errors.md#state-key-missing) | 2 | The feature `input` is built in, and `--state-key-file` is not given |
<!-- end: input -->
<!-- only: content-oci -->
| [`runtime-mounts-refused`](errors.md#runtime-mounts-refused) | 2 | `--allow-runtime-mounts` is given |
<!-- end: content-oci -->
