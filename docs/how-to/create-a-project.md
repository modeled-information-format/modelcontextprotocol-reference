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
   | Project name | At most 40 lower-case letters, digits, and single hyphens, with a letter first. It becomes the name of the program and the start of each crate's name. `build`, `deps`, `examples`, `incremental`, and names that clash with a library are refused |
   | Description | 1 to 100 characters |
   | Namespace | A domain that you control, in reverse, such as `com.example`, with at most 100 characters. Start each part with a letter, because the names of extensions need that |
   | Features | What the server can do. [Features](../reference/features.md) explains each one |

   Choose every feature that you may need. The code of the others is left out, and no command adds it later. A feature
   that you have can be left out of each build.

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
