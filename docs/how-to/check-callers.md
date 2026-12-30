---
diataxis_type: how-to
---

# Check who calls

This needs the feature `auth`, which also turns on `http`. The server then answers only requests with an access
token that your authorization server made for it. It gives out no tokens itself.

## What you need

An authorization server that:

- signs its access tokens as JSON Web Tokens, with RS256, RS384, RS512, PS256, PS384, PS512, ES256, ES384, or EdDSA.
  A token that only the authorization server can read is refused
- publishes its metadata and its keys over HTTPS, as RFC 8414 or OpenID Connect Discovery describes
- puts the address of this server into `aud`, because clients ask for a token for that address

## Turn it on

1. At the authorization server, register this server under its public address, such as
   `https://mcp.example.com/mcp`. Add a scope that every request needs, such as `mcp:read`, and
   one for tools that change something, such as `mcp:write`.
2. Start the server with that address and the address of the issuer. Give both exactly as the tokens have
   them, to the last slash:

   ```bash
   mcpref http --listen 0.0.0.0:8080 --public-url https://mcp.example.com/mcp \
     --issuer https://login.example.com --scope mcp:read
   ```

3. Check that a request without a token is refused. This prints `401`:

   ```bash
   curl --silent --output /dev/null --write-out '%{http_code}\n' --request POST \
     --header 'Host: mcp.example.com' http://127.0.0.1:8080/mcp
   ```

4. Give your client the public address. It finds the authorization server by itself, from
   `/.well-known/oauth-protected-resource/mcp`. Your proxy has to pass on that path too.

<!-- only: input -->
The feature `input` also needs `--state-key-file`, as [Serve clients over HTTP](serve-over-http.md) explains.
<!-- end: input -->

## Choose the scopes

| Request | Scope that it needs |
|---|---|
| Any | The one that `--scope` names. Without that option, any token for this server is enough |
| A call to a tool that is not marked as only reading | The one that `--write-scope` names, which is `mcp:write` unless you change it |

<!-- only: tasks -->
An answer to a question of a task needs the scope that the tool of the task needs.
<!-- end: tasks -->

The scope for writing includes the other one. A token that lacks a scope gets the status 403 with the name of
the scope, so that the client can ask for it. The scopes come from `scope` or `scp` in the token.

## If the issuer has a private certificate

The server trusts the certificate authorities that Mozilla trusts. Add those of your company in a PEM file:

```bash
docker run --rm --read-only --cap-drop ALL --security-opt no-new-privileges \
  --publish 127.0.0.1:8080:8080 --stop-timeout 30 --volume "$PWD/company.pem:/company.pem:ro" \
  mcpref http --listen 0.0.0.0:8080 --public-url https://mcp.example.com/mcp \
  --issuer https://login.internal.example --ca-file /company.pem
```

The image needs the features `http` and `auth`.
[Run it in a container](serve-over-http.md#run-it-in-a-container) shows how to build it.

## If a token is refused

The client is told only that its token is not valid. The [log](../reference/logs.md) says why, in the `subject`
of the event `token_refused`:

| Subject | Check |
|---|---|
| `form` | The token is a signed JSON Web Token for access, and not one of another type, such as a grant. Its signature is one of those in [What you need](#what-you-need) |
| `issuer` | `--issuer` is exactly what the token has in `iss` |
| `audience` | `aud` holds the public address. If your authorization server uses another name, give it with `--audience` |
| `signature` | The key that signed the token is among those that the issuer publishes now |
| `time` | The token has not expired, and both clocks are right. They may differ by 30 seconds |
| `caller` | `sub` holds the user, or `client_id` the program, with at most 255 bytes |
| `scope` | The token has the scope that the request needs |
| `unreachable` | The server can reach the issuer. The metadata has to name exactly the address in `--issuer`, and an `https` address for the keys. The client got the status 503 |

The server reads the issuer's keys when the first token comes, and again after an hour or when a token names
an unknown key, but at most once in 10 seconds. If the issuer cannot be reached, the last keys count for a day.

## Next

- [Let a program in without a user](let-programs-in.md)
- [Let a company decide who may call](let-a-company-decide.md)
