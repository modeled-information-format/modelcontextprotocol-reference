# Security policy

## Report a vulnerability

Do not open a public issue. Use GitHub private vulnerability reporting:
<https://github.com/modeled-information-format/modelcontextprotocol-reference/security/advisories/new>. We answer within 72
hours and agree on a fix and a disclosure date with you.

## What this project can touch

The program reads standard input, and the files that `--content`, `--state-key-file`, and `--ca-file` name. It writes
standard output, standard error, and the files that `--log-file` and `--audit-file` name, and no other. With the feature `http`, it opens the port that
`--listen` names. With `auth`, it connects over HTTPS to the issuers that `--issuer` names, and to the address
of the keys in their metadata. With `events-webhook`, it sends requests over HTTPS to addresses that callers with a
token choose, but only on the public internet, and never through a proxy. With `telemetry`, it sends traces to the collector that `--trace-export` names,
and opens the port that `--metrics` names.
The issuer may be at a plain `http` address only on this computer. Traces may cross the network without encryption if
`--trace-export` names an `http` address, except when the environment holds headers for the collector, such as a
password. Requests to issuers and collectors on other computers use the proxy that the environment names, if there is one.

Your own tools can do more: each one runs with all the rights of the program.

The server itself checks the host and origin of each request over HTTP, tokens and their scopes, the arguments of every
tool, and the files that it serves. It refuses to start where others could reach it without authorization or encryption,
unless an option accepts that.

This is left to you: HTTPS and a limit on connections ([Serve clients over HTTP](docs/how-to/serve-over-http.md)), who
gets a token ([Check who calls](docs/how-to/check-callers.md)), who can read the metrics, and who can read the audit log.

This section changes with each feature that adds to it.

## Supported versions

There is no release yet. Once there is, the latest one receives fixes.
