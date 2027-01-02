---
id: 2dba72fd-c9a9-4f4d-8f70-ec73b91e26dc
type: procedural
created: '2027-01-01T00:50:00Z'
modified: '2027-01-02T02:25:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to take an update from the template"
description: "Update the published mcpref-* crate dependencies in a generated project, and repair what is the project's own."
tags:
  - how-to
  - mcp
  - update-from-the-template
temporal:
  '@type': TemporalMetadata
  validFrom: '2027-01-01T00:50:00Z'
  recordedAt: '2027-01-02T02:25:00Z'
relationships:
  - type: relates-to
    target: /explanation/how-the-server-is-built.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to take an update from the template"
  entity_type: how-to-guide
---

# How to take an update from the template

Do this when the template has published a newer version of its `mcpref-*` crates on crates.io and your project should
take the fix or feature. Because your project holds only its own crates and pulls `mcpref-*` through Cargo, an update
is a standard Cargo dependency bump.
[Why the server is built from small crates](../explanation/how-the-server-is-built.md#two-kinds-of-crates) explains how
the crates are split.

An agent can do these steps for you. Each project has the skill `update-template` in `.claude/skills`.

## Prerequisites

- The tools that [CONTRIBUTING.md](../../CONTRIBUTING.md) lists
- Network access to crates.io
- A terminal in the root folder of the project
- Every change committed: `git status --short` prints nothing

## Steps

1. Check the latest version of `mcpref-server` on crates.io and read the template's `CHANGELOG.md` for any entry
   marked **Breaking:** between your current version and the target version.

2. Start a branch:

   ```bash
   git switch -c update-template
   ```

3. Raise the version of every `mcpref-*` entry under `[workspace.dependencies]` in your root `Cargo.toml` to the new
   version (for example `mcpref-server`, `mcpref-core`, `mcpref-tools`, `mcpref-events`, and `mcpref-testkit`). Keep
   every entry that is your own.

4. Update `Cargo.lock` for the `mcpref-*` packages:

   ```bash
   cargo update --workspace
   ```

   For a compatible patch update within the same SemVer range, `cargo update -p mcpref-server` updates the lock file
   without changing `Cargo.toml`.

5. Repair your own crates if the changelog listed any **Breaking:** changes. Run `cargo check --workspace --all-targets`
   to find every compiler error in your crates.

6. Check the project, and commit:

   ```bash
   just check
   git add -A
   git commit -m "chore: update mcpref crates to X.Y.Z"
   ```

When `just check` ends without an error, the project uses the newer `mcpref-*` crates. Merge the branch as you merge
any other change.

Updating the `mcpref-*` crates leaves your pages, scripts, and workflows as they are.

## If you have an older project with copied crates

A project generated before the `mcpref-*` crates were published holds `crates/mcpref-*` folders (and possibly
`template.toml`). To move it to crates.io dependencies:

1. Generate a new project with the same name and features.
2. Copy your own code into it: your tool files into `<project>-custom`, your event files into `<project>-custom-events`,
   and any custom feature crates you added.
3. Copy your content, pages, and custom settings.
4. Run `just check`.

From then on, the project takes updates through Cargo as this page describes.
