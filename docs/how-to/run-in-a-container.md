---
diataxis_type: how-to
---

# Run the server in a container

The image is built `FROM scratch`: it holds the program and nothing else. You need Docker.

1. Build the image for your own processor:

   ```bash
   docker build --tag mcpref .
   ```

   To choose the features, add `--build-arg FEATURES=` and a list, such as `stdio,tools`. The list
   replaces the default features, and needs at least one transport.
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

<!-- only: tools -->
## Keep an audit log

The file system is read-only, and the program runs as user 65532. Give it a volume that this user may
write to. Docker's `tmpfs` option does that for a trial, and forgets the file at the end:

1. Before the name of the image, add `--tmpfs /audit:uid=65532,mode=0700`.
2. At the end of the command, add the transport if it is not there yet, and then
   `--allow-writes --audit-file /audit/audit.jsonl`.

<!-- only: stdio -->
For example:

```bash
docker run --rm --interactive --read-only --cap-drop ALL \
  --security-opt no-new-privileges --network none \
  --tmpfs /audit:uid=65532,mode=0700 \
  mcpref stdio --allow-writes --audit-file /audit/audit.jsonl
```
<!-- end: stdio -->

For real use, mount a folder that belongs to user 65532, with `--volume /path/to/folder:/audit`.
<!-- end: tools -->

<!-- only: content -->
To give the server files to serve, [mount a content image](mount-content.md).
<!-- end: content -->

## Check the image

This builds the image for x86-64 and ARM64, and checks that each one holds only the program, runs with
these limits, answers a client, and stops when it is asked to:

```bash
just container
```
