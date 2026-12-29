---
diataxis_type: how-to
---

# Let a company decide who may call

With
[Enterprise-Managed Authorization](https://modelcontextprotocol.io/extensions/auth/enterprise-managed-authorization),
the identity provider of a company decides which of its people may use this server. They sign in once, and are not
asked again for each server. First set the server up to [check who calls](check-callers.md).

1. Choose an authorization server that accepts grants of the type ID-JAG. The extension's page lists some. Its
   metadata has to hold `urn:ietf:params:oauth:grant-profile:id-jag` in `authorization_grant_profiles_supported`.
2. In that authorization server, trust the company's identity provider.
3. In the identity provider, let the client ask for grants for that authorization server, and choose the
   people who may use this server.
4. Add `--enterprise-managed` to the options of the server. This lists the extension in `server/discover`, so
   that clients know:

   ```bash
   mcpref http --listen 0.0.0.0:8080 --public-url https://mcp.example.com/mcp \
     --issuer https://login.example.com --enterprise-managed
   ```

`--issuer` names the authorization server and not the identity provider. A client that sends the grant itself
is refused, because a grant is not an access token.

When the company takes a person's access away, the identity provider makes no more grants. A token that was
already made counts until it expires, so let tokens expire soon.
