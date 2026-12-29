---
diataxis_type: reference
---

# Command line

```text
mcpref stdio [OPTIONS]
```

`stdio` serves one client over standard input and output, and stops when the input ends or the program
gets an interrupt or terminate signal. Calls that are running when the input ends are finished first,
if that takes at most ten minutes.

| Option | Default | Meaning |
|---|---|---|
| `--log-level LEVEL` | `info` | The least serious events to log: `off`, `error`, `warn`, `info`, or `debug` |
| `--log-file PATH` | Standard error | Add the log to this file |

<!-- only: tools -->
These options are for the tools:

| Option | Default | Meaning |
|---|---|---|
| `--allow-writes` | Off | Turn on the tools that change something. Needs `--audit-file` |
| `--audit-file PATH` | None | Add a record of every change to this file. Needs `--allow-writes`. A new file can be read only by the user that runs the program |
| `--max-result-characters NUMBER` | 25000 | At least 1. The longest result or error of a tool that only reads, and the longest error when a call is refused. A longer one is refused, never shortened. An error of under about 70 characters is always kept |
| `--max-calls NUMBER` | 32 | How many tool calls may run at once, from 1 to 256. The next one is told to try again |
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
| `--state-key-file PATH` | A new key at each start | The file with the key that signs what a client keeps while the user answers. It needs at least 32 bytes, for example from `openssl rand -hex 32` |
<!-- end: input -->

## Exit codes

| Code | Meaning |
|---|---|
| 0 | The client left, or the system asked the program to stop |
| 2 | An option is wrong or missing |
| 4 | A file cannot be used |
| 5 | The connection failed |
| 70 | A mistake in the program |

[Errors](errors.md) describes each problem and what to do.
