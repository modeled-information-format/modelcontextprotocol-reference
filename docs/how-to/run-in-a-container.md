---
id: f97d9cb3-01d8-48c8-a82c-52f38078a1bf
type: procedural
created: '2026-12-29T13:22:32Z'
modified: '2026-12-31T23:15:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to run the server in a container"
description: "Build a minimal image, and connect a client to it."
tags:
  - how-to
  - mcp
  - run-in-a-container
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /how-to/serve-over-http.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /how-to/mount-content.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to run the server in a container"
  entity_type: how-to-guide
---

# How to run the server in a container

Do this to give the server to others as one image, or to run it with as few rights as possible.

## Prerequisites

- Docker, running
- A terminal in the root folder of this project
<!-- only: stdio -->
- An MCP client that can start a command
<!-- end: stdio -->
- For [Check the image](#check-the-image), the tools that [CONTRIBUTING.md](../../CONTRIBUTING.md) lists for `just release`

## Build the image and run it

1. Build the image for your own processor:

   ```bash
   docker build --tag mcpref .
   ```

   To choose the features, add `--build-arg FEATURES=` and a list with commas. The list replaces
   the default features, and needs at least one transport.
   <!-- only: stdio -->
2. Run it with nothing that it does not need:

   ```bash
   docker run --rm --interactive --read-only --cap-drop ALL \
     --security-opt no-new-privileges --network none mcpref
   ```

   The server waits for a client on standard input. Press Ctrl+C to stop it.
3. Give your MCP client the same command. Many clients read it in this form:

   ```json
   {
     "mcpServers": {
       "mcpref": {
         "command": "docker",
         "args": [
           "run", "--rm", "--interactive", "--read-only", "--cap-drop", "ALL",
           "--security-opt", "no-new-privileges", "--network", "none", "mcpref"
         ]
       }
     }
   }
   ```

   The client now connects, and shows what the server offers.
   <!-- end: stdio -->

<!-- only: http -->
To serve clients over HTTP, [run it on the network](serve-over-http.md#run-it-in-a-container).
<!-- end: http -->

<!-- only: stdio -->
Remove `--network none` if one of your tools reaches another system.
<!-- only: telemetry -->
Remove it as well to send traces or to serve metrics.
<!-- end: telemetry -->
<!-- end: stdio -->

[Command line](../reference/command-line.md) lists the options that you can add at the end of the command.
[Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md#little-to-attack) says why the image holds
only the program.

<!-- only: tools -->
## Keep an audit log

The file system is read-only, and the program runs as user 65532. Give it a volume that this user may
write to. Docker's `tmpfs` option does that for a trial, and forgets the file at the end:

1. Before the name of the image, add `--tmpfs /audit:uid=65532,mode=0700`.
2. At the end of the command, add the transport if it is not there yet, and then
   `--allow-writes --audit-file /audit/audit.jsonl`.
3. For real use, mount a folder that belongs to user 65532 in place of `--tmpfs`, with
   `--volume /path/to/folder:/audit`.

<!-- only: stdio -->
For example, for a trial:

```bash
docker run --rm --interactive --read-only --cap-drop ALL \
  --security-opt no-new-privileges --network none \
  --tmpfs /audit:uid=65532,mode=0700 \
  mcpref stdio --allow-writes --audit-file /audit/audit.jsonl
```

<!-- end: stdio -->
Each change that a tool makes now adds two records to the file. [Logs](../reference/logs.md#the-audit-log) describes
them.
<!-- end: tools -->

<!-- only: content -->
To give the server files to serve, [mount a content image](mount-content.md).
<!-- end: content -->

## Check the image

1. Build and check the image for x86-64 and ARM64:

   ```bash
   just container
   ```

2. Look for a line with the size for each processor, such as `ok: amd64, 9000 KiB` and `ok: arm64, 8000 KiB`. Each image then holds only the
   program, runs with these limits, answers a client, and stops when it is asked to.
