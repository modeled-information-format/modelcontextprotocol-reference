# Security policy

## Report a vulnerability

Do not open a public issue. Use GitHub private vulnerability reporting:
<https://github.com/modeled-information-format/modelcontextprotocol-reference/security/advisories/new>. We answer within 72
hours and agree on a fix and a disclosure date with you.

## What this project can touch

The program reads standard input and writes standard output and standard error. It writes to the files
that `--log-file` and `--audit-file` name, and to no other. With the feature `http`, it opens the port that
`--listen` names. With `auth`, it connects over HTTPS to the issuers that `--issuer` names, and to the address
of the keys in their metadata. With `events-webhook`, it sends requests over HTTPS to addresses that callers with a
token choose, but only on the public internet, and never through a proxy. With `telemetry`, it sends traces to the collector that `--trace-export` names,
and opens the port that `--metrics` names.
Your own tools can do more: each one runs with all the rights of the program.
This section changes with each feature that adds to it.

## Supported versions

There is no release yet. Once there is, the latest one receives fixes.
