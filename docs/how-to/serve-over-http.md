---
diataxis_type: how-to
---

# Serve clients over HTTP

This needs the feature `http`. One server then answers many clients at `/mcp`, with revision 2026-07-28 of
Streamable HTTP.

## Try it on this computer

<!-- only: input -->
The feature `input` needs a key first. Make one, and add `--state-key-file state.key` to each command that
starts the server. Every copy of the server needs the same key:

```bash
(umask 077 && openssl rand -hex 32 > state.key)
```
<!-- end: input -->

<!-- only: server-card -->
The feature `server-card` needs the address that clients use. Add `--public-url http://localhost:8080/mcp`, and see
[Tell clients about the server](publish-a-card.md).
<!-- end: server-card -->

1. Start the server:

   ```bash
   cargo run --features http -- http
   ```

2. Check that it answers:

   ```bash
   curl --fail http://127.0.0.1:8080/readyz && echo ready
   ```

3. Give your client the address `http://127.0.0.1:8080/mcp`.

Only programs on this computer can reach it. Requests from web pages are refused.

The commands below call the program `mcpref`. Build it with `cargo build --release` and the same `--features`, and
find it at `target/release/mcpref`.

## Let other computers use it

The server refuses to start in a way that opens it to others until you have made two decisions.

1. **Encryption.** The server has no HTTPS of its own. Put a proxy in front of it, and give the address that
   clients use:

   ```bash
   mcpref http --listen 0.0.0.0:8080 --public-url https://mcp.example.com/mcp …
   ```

   An `https` address says that the proxy encrypts the requests. Only `--allow-plain-http` accepts a network
   without encryption. There is then no public address, so also name each host that clients use, such as
   `--allow-host 192.0.2.10:8080`. Requests for any other host get the status 403.
2. **Authorization.** `--allow-no-authorization` accepts that anyone who reaches the server can use everything
   it offers. Use it only on a network that you trust.
   <!-- only: auth -->
   Otherwise, let the server [check who calls](check-callers.md).
   <!-- end: auth -->

This also applies to a server at a local address that you give a public address or another host with
`--allow-host`, because a proxy on the same computer can open it too.

The proxy has to:

- pass on the `Host` that the client sent, or a name that you allow with `--allow-host`
- pass on `text/event-stream` answers as they come, and allow a pause of more than 15 seconds in them
- limit how many connections one client may open, because the server does not

## Let a web page use it

Name each page's origin. Every other origin is refused, except the local address of the server itself:

```bash
mcpref http --allow-origin https://app.example.com
```

## Run it in a container

A container has a network of its own, so the server has to listen on all of its addresses. Here Docker opens
the port only to this computer:

<!-- only: template -->
In this repository, `http` is off by default. Add a list to the first command, such as
`--build-arg FEATURES=http,tools,resources,prompts`. It replaces the default features, so name every feature that you
use, such as `auth` for `--issuer`, or `skills` for the sample content.
<!-- end: template -->

```bash
docker build --tag mcpref .
docker run --rm --read-only --cap-drop ALL --security-opt no-new-privileges \
  --publish 127.0.0.1:8080:8080 --stop-timeout 30 \
  mcpref http --listen 0.0.0.0:8080 --allow-no-authorization --allow-plain-http
```

<!-- only: input -->
With the feature `input`, the container also needs the key from the first step:

1. Make a copy for the container: `cp state.key container.key`. On Linux, also let the user of the image read
   it: `sudo chown 65532 container.key`.
2. Before the name of the image, add `--volume "$PWD/container.key:/state.key:ro"`.
3. At the end of the command, add `--state-key-file /state.key`.
<!-- end: input -->

<!-- only: server-card -->
With the feature `server-card`, also add `--public-url http://localhost:8080/mcp` at the end.
<!-- end: server-card -->

When it is told to stop, the server gives running requests 20 seconds. Docker allows only 10 unless you give
`--stop-timeout`. Kubernetes allows 30.

## Health checks

| Path | Answer |
|---|---|
| `/livez` | 200 while the program runs |
| `/readyz` | 200 while it takes requests. Once it is told to stop, it takes no new connections, and answers 503 on those that are open |

Both answer any `Host`, need no token, and give no reasons. For Kubernetes:

```yaml
livenessProbe:
  httpGet: { path: /livez, port: 8080 }
readinessProbe:
  httpGet: { path: /readyz, port: 8080 }
```
