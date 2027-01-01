---
id: 20579d8f-5b9f-4f11-8105-5b5993dd659c
type: procedural
created: '2026-12-29T13:22:32Z'
modified: '2027-01-01T00:50:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to create a project from the template"
description: "Make your own server from this template."
tags:
  - how-to
  - mcp
  - create-a-project
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /reference/features.md
  - type: relates-to
    target: /explanation/how-the-server-is-built.md
  - type: relates-to
    target: /how-to/add-a-tool.md
  - type: relates-to
    target: /how-to/run-in-a-container.md
  - type: relates-to
    target: /how-to/update-from-the-template.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to create a project from the template"
  entity_type: how-to-guide
---

# How to create a project from the template

Do this when you start a new MCP server. You get a project of your own that holds only the features you choose.

## Prerequisites

- `cargo-generate` 0.26 or later
- Node 22 or later
- The other tools that [CONTRIBUTING.md](../../CONTRIBUTING.md) lists
- A terminal in the folder that will hold the new project

## Steps

1. Generate the project:

   ```bash
   cargo generate --git https://github.com/modeled-information-format/modelcontextprotocol-reference
   ```

2. Answer the questions:

   | Question | Give |
   |---|---|
   | Project name | At most 40 lower-case letters, digits, and single hyphens, with a letter first. It becomes the name of the program, and the start of the names of the two crates for your own tools and events. The crates of the template keep their names, which start with `mcpref`. `build`, `deps`, `examples`, `incremental`, a name that starts with `mcpref`, and names that clash with a library are refused |
   | Description | 1 to 100 characters |
   | Namespace | A domain that you control, in reverse, such as `com.example`, with at most 100 characters. Start each part with a letter |
   | Features | What the server can do. [Features](../reference/features.md) explains each one |

   Choose every feature that you may need. The crates of the others stay in the project, but the server leaves them
   out and never builds them, and no command adds them later. A feature that you have can be left out of each build.
   [Why the server is built from small crates](../explanation/how-the-server-is-built.md#features-are-chosen-when-you-build) says why.

3. Agree to the command `node template/setup.mjs`. It gives the program and your own crates the project's name,
   and takes what you did not choose out of the server. It changes no other crate of the template. Read it first if you like: it is in the template's `template` folder.
   `cargo-generate` then lists every file as `Skipped`. That is expected.

   If an answer cannot be used, the script says why. Delete the empty folder that `cargo-generate` leaves
   behind before you try again.
4. Check the project:

   ```bash
   cd <project name>
   just check
   ```

When `just check` ends without an error, the project is ready for your own code.

The project holds two kinds of crates. Those with the project's name are yours: the program's crate, and the crates
for your own tools and events. Put your code there. Those whose names start with `mcpref-` are the template's. Do not
edit, rename, or remove one: `template.toml` records each of them, and `just check` fails when one differs from it. In
return, the project can [take an update from the template](update-from-the-template.md).

The checks build the crates that the project's `justfile` names with `-p`, and no other. `just new feature` adds
its crate there. If you add a crate by hand, name it in each of those lines too. Otherwise its tests never run.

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
