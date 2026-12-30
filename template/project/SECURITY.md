# Security policy

## Report a vulnerability

Do not open a public issue. Add here how to reach you in private.

## What this project can touch

The program reads standard input and writes standard output and standard error. It reads and writes only the files
that its options name.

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

<!-- only: https -->
Requests to an issuer or a collector on another computer use the proxy that the environment names, if there is one.
<!-- end: https -->
<!-- only: telemetry -->
Traces cross the network without encryption if `--trace-export` names an `http` address on another computer. Who can read
the metrics is left to you.
<!-- end: telemetry -->
<!-- only: tools -->
Who can read the audit log is left to you. It holds the names of callers.
<!-- end: tools -->

<!-- only: http -->
HTTPS and a limit on connections are left to you.
[Serve clients over HTTP](docs/how-to/serve-over-http.md) says what the proxy in front of the server has to do.
<!-- end: http -->
<!-- only: auth -->
Who gets a token is decided by your authorization server.
<!-- end: auth -->

Your own code can do more: it runs with all the rights of the program. Keep this section up to date.
