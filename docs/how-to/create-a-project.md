---
diataxis_type: how-to
---

# Create a project from the template

You need `cargo-generate` 0.26 or later, Node 22 or later, and the tools that
[CONTRIBUTING.md](../../CONTRIBUTING.md) lists.

1. Generate the project:

   ```bash
   cargo generate --git https://github.com/modeled-information-format/modelcontextprotocol-reference
   ```

2. Answer the questions:

   | Question | Give |
   |---|---|
   | Project name | At most 40 lower-case letters, digits, and single hyphens. It becomes the name of the program and the start of each crate's name |
   | Description | 1 to 100 characters |
   | Namespace | A domain that you control, in reverse, such as `com.example` |
   | Features | `stdio`, `http`, or both, and `tools` if the server has tools, and `resources` and `prompts` if it serves files. `skills` serves steps that a model follows, with their files. `completion` suggests values while a person fills in a prompt, `input` lets a tool ask the user, `tasks` lets it go on working after its answer, `apps` lets it show a result as a page, and `subscriptions` tells clients what changed. `events` tells them what happens in another system, and `events-webhook` sends that to an address that they name. `auth` lets in only callers with a token, over HTTP. `server-card` tells clients about the server before they connect, over HTTP. `telemetry` sends traces and serves metrics. `example` adds two samples |

3. Agree to the command `node template/setup.mjs`. It renames the crates and removes what you did not
   choose. Read it first if you like: it is in the template's `template` folder.
   `cargo-generate` then lists every file as `Skipped`. That is expected: the script has already changed them.
4. Check the project:

   ```bash
   cd <project name>
   just check
   ```

If an answer cannot be used, the script says why. Delete the empty folder that `cargo-generate` leaves
behind before you try again.

## Without questions

Give every answer on the command line. `--allow-commands` agrees to the command in step 3:

```bash
cargo generate --git https://github.com/modeled-information-format/modelcontextprotocol-reference \
  --silent --allow-commands --name weather \
  -d description="Weather forecasts" -d namespace=com.example -d features=stdio,tools
```

## Next

- [Add a tool](add-a-tool.md)
- [Run the server in a container](run-in-a-container.md)
