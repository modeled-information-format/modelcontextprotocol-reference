---
diataxis_type: how-to
---

# Let a program in without a user

A job that runs at night has nobody who can sign in. With
[OAuth Client Credentials](https://modelcontextprotocol.io/extensions/auth/oauth-client-credentials), it gets a
token for itself. First set the server up to [check who calls](check-callers.md).

1. At the authorization server, register the program as a client that may use the grant `client_credentials`.
   Let it prove who it is with a key of its own (`private_key_jwt`), or with a secret if that is not possible.
2. Allow it only the scopes that it needs. Leave out the scope for writing if it only reads.
3. Add `--client-credentials` to the options of the server. This lists the extension in `server/discover`, so
   that clients know:

   ```bash
   mcpref http --listen 0.0.0.0:8080 --public-url https://mcp.example.com/mcp \
     --issuer https://login.example.com --client-credentials
   ```

4. Give the program the public address of the server and its credentials. Its MCP library asks for the token.

The option changes only what clients are told. The server checks these tokens like any other, with or without
it: the authorization server decides which ones to make.

## Who is the caller?

A token without a user counts for the program. The server takes its name from `client_id`, or from `azp`, when
`sub` is missing or holds the same name. A token that names neither a user nor a client is refused.

A name starts with the issuer, so two issuers cannot mix up their callers:

| Token of | Caller, as the audit log shows it |
|---|---|
| The user `ana` | `https://login.example.com user ana` |
| The program `nightly-report` | `https://login.example.com client nightly-report` |

If your authorization server gives a program a `sub` that is not its `client_id`, the program looks like a user
with that name. It still cannot be taken for another caller of that issuer, because `sub` is unique there.
