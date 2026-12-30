---
diataxis_type: reference
---

# Command line

```text
mcpref TRANSPORT [OPTIONS]
```

<!-- only: stdio -->
`stdio` serves one client over standard input and output, and stops when the input ends or the program
gets an interrupt or terminate signal. Calls that are running when the input ends are finished first,
if that takes at most ten minutes. After a signal, they have about two seconds, and are then stopped.
<!-- end: stdio -->

<!-- only: http -->
`http` serves many clients at `/mcp`, until the program gets an interrupt or terminate signal. It then takes
no more requests, and gives those that run 20 seconds to finish. A client that takes more than 30 seconds to
send the headers of a request, or the next part of its body, is dropped. A request may have at most 4 MiB.
<!-- end: http -->

| Option | Default | Meaning |
|---|---|---|
| `--log-level LEVEL` | `info` | The least serious events to log: `off`, `error`, `warn`, `info`, or `debug` |
| `--log-file PATH` | Standard error | Add the log to this file |
| `--help` | | List the options of a transport. Without a transport, list the transports |

`mcpref --version` prints the version.

<!-- only: http -->
These options are for `http`. [Serve clients over HTTP](../how-to/serve-over-http.md) explains how to choose
them:

| Option | Default | Meaning |
|---|---|---|
| `--listen ADDRESS` | `127.0.0.1:8080` | An IP address of this computer, and a port. Port 0 stands for any free one, which the log names |
| `--public-url URL` | None | The address that clients use, such as `https://mcp.example.com/mcp`. Its host is allowed. It has to be `https`, except on this computer, and says that a proxy uses HTTPS |
| `--allow-host HOST` | None | Another host that clients may ask for. Without a port, every port is allowed. `localhost`, `127.0.0.1`, `[::1]`, and a local address that `--listen` names are always allowed. Repeat it for more |
| `--allow-origin ORIGIN` | None | A web page that may use the server. Without a port, it is the usual one, 443 or 80. Repeat it for more |
| `--allow-no-authorization` | Off | Accept that anyone who reaches the server can use it |
| `--allow-plain-http` | Off | Accept that requests cross the network without encryption |

The last two are needed only when other computers can reach the server: it listens on an address that is not
local, or accepts a host that is not.
<!-- end: http -->

<!-- only: server-card -->
With the feature `server-card`, `http` needs `--public-url`. It then also serves the card at `/mcp/server-card`
and the AI Catalog at `/.well-known/ai-catalog.json`.
[Tell clients about the server](../how-to/publish-a-card.md) explains them.
<!-- end: server-card -->

<!-- only: auth -->
These options are for `http` too. [Check who calls](../how-to/check-callers.md) explains them:

| Option | Default | Meaning |
|---|---|---|
| `--issuer URL` | None | Let in only callers with a token from this authorization server. It has to be `https`, except on this computer. Needs `--public-url`. Repeat it for more |
| `--audience TEXT` | The public address | The name of this server in tokens |
| `--scope SCOPE` | None | The scope that every request needs |
| `--write-scope SCOPE` | `mcp:write` | The scope that a tool needs unless it is marked as only reading. It includes the other one |
| `--client-credentials` | Off | List OAuth Client Credentials in `server/discover`. [Let a program in](../how-to/let-programs-in.md) explains it |
| `--enterprise-managed` | Off | List Enterprise-Managed Authorization in `server/discover`. [Let a company decide](../how-to/let-a-company-decide.md) explains it |

Each of the others needs `--issuer`. With it, `--allow-no-authorization` is not needed, and has no effect.

<!-- only: tasks -->
A reply to a question of a task needs the scope that the task's tool needs.
<!-- end: tasks -->
<!-- end: auth -->

<!-- only: telemetry -->
These options are for traces and metrics. [Watch the server](../how-to/watch-the-server.md) explains them:

| Option | Default | Meaning |
|---|---|---|
| `--trace-export URL` | None | Send a trace of each request to this OpenTelemetry collector, such as `http://127.0.0.1:4318/v1/traces` |
| `--metrics ADDRESS` | None | Serve metrics at `/metrics` on this IP address and port, such as `127.0.0.1:9464`. Port 0 stands for any free one, which the log names |
| `--allow-open-metrics` | Off | Accept that other computers can read the metrics. Needs `--metrics` |
<!-- end: telemetry -->

<!-- only: https -->
This option is for every request that the server itself makes to another system:

| Option | Default | Meaning |
|---|---|---|
| `--ca-file PATH` | None | Also trust the certificate authorities in this PEM file |

If the environment names a proxy, such as in `HTTPS_PROXY`, these requests use it. Those to this computer never
do.
<!-- only: events-webhook -->
Those to webhooks never use a proxy, because it could lead them into your own network.
<!-- end: events-webhook -->
<!-- end: https -->

<!-- only: tools -->
These options are for the tools:

| Option | Default | Meaning |
|---|---|---|
| `--allow-writes` | Off | Turn on the tools that change something. Needs `--audit-file` |
| `--audit-file PATH` | None | Add a record of every change to this file. Needs `--allow-writes`. A new file can be read only by the user that runs the program |
| `--max-result-characters NUMBER` | 25000 | At least 1. The longest result or error of a tool that only reads, and the longest error when a call is refused. A longer one is refused, never shortened. An error of under about 70 characters is always kept |
| `--max-calls NUMBER` | 32 | How many tool calls may run at once, from 1 to 256. The next one is told to try again |

<!-- only: input -->
A result for which the user answered a question is never refused for its length.
<!-- end: input -->
<!-- end: tools -->

<!-- only: content -->
These options are for the content:

| Option | Default | Meaning |
|---|---|---|
| `--content FOLDER` | None | Serve the files in this folder. They are read once, when the server starts |
| `--skip-bad-content` | Off | Start without the files that cannot be served, instead of stopping. Needs `--content` |
<!-- end: content -->

<!-- only: input -->
This option is for questions to the user:

| Option | Default | Meaning |
|---|---|---|
| `--state-key-file PATH` | A new key at each start. `http` needs one | The file with the key that signs what a client keeps while the user answers. It needs at least 32 bytes, for example from `openssl rand -hex 32` |
<!-- end: input -->

<!-- only: events -->
This option is for events. [Tell clients about events](../how-to/publish-events.md) explains them:

| Option | Default | Meaning |
|---|---|---|
| `--max-event-streams NUMBER` | 64 | How many streams of events may be open at once, from 1 to 1024. One caller with a token may have a quarter of them. The next one is told to try again |
<!-- end: events -->

<!-- only: events-webhook -->
These options are for webhooks. They have no effect without `--issuer`.
[Send events to webhooks](../how-to/send-events-to-webhooks.md) explains them:

| Option | Default | Meaning |
|---|---|---|
| `--max-webhooks NUMBER` | 1000 | How many webhook subscriptions there may be, from 1 to 10000. One caller can have a tenth of them, and at least one |
| `--trust-webhook-host URL` | None | Send events to every address on this host and port without asking it first, such as `https://hooks.example.com`. The port is 443 unless given. Repeat it for more |
<!-- end: events-webhook -->

<!-- only: tasks -->
These options are for tasks. [Run long work as a task](../how-to/run-long-work.md) explains them:

| Option | Default | Meaning |
|---|---|---|
| `--max-tasks NUMBER` | 32 | How many tasks may run at once, from 1 to 128. One caller with a token may have half of them, and may keep 100 with those that have ended. A call that would start another one is told to try again |
| `--max-task-seconds SECONDS` | 3600 | The longest that a task may take, whatever its tool allows, from 1 to 604800, which is a week |
<!-- end: tasks -->

## Exit codes

| Code | Meaning |
|---|---|
| 0 | The client left, the system asked the program to stop, or it printed its help or version |
| 2 | An option is wrong or missing |
| 4 | A file cannot be used |
| 5 | The connection failed, or the address cannot be used |
| 70 | A mistake in the program |

[Errors](errors.md) describes each problem and what to do.
