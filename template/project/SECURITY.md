# Security policy

## Report a vulnerability

Do not open a public issue. Add here how to reach you in private.

## What this project can touch

The program reads standard input and writes standard output and standard error. It writes to the files
that its options name, and to no other.

<!-- only: http -->
Over HTTP, it opens the port that `--listen` names.
<!-- end: http -->
<!-- only: auth -->
It connects over HTTPS to the issuers that `--issuer` names, and to the address of the keys in their metadata.
<!-- end: auth -->
<!-- only: events-webhook -->
It sends requests over HTTPS to addresses that callers with a token choose, but only on the public internet, and
never through a proxy.
<!-- end: events-webhook -->
<!-- only: telemetry -->
It sends traces to the collector that `--trace-export` names, and opens the port that `--metrics` names.
<!-- end: telemetry -->

Your own code can do more: it runs with all the rights of the program. Keep this section up to date.
