# AGENTS.md

Guidance for coding agents in this repository.

## What this is

A Model Context Protocol (MCP) server in Rust. Read `README.md`, then `docs/README.md`.

## Layout

| Path | Holds |
|---|---|
| `crates/` | One crate for each feature. A crate whose name starts like `mcpref-core` is the template's. `crates/mcpref` is the program: it holds the name, the features, and what this project adds |
| `docs/` | How-to and reference pages |
| `scripts/` | What the task runner and the workflows run |
<!-- only: content -->
| `content/` | Files to serve |
<!-- end: content -->

## Rules

- **Check the source first.** Confirm a claim about MCP in the 2026-07-28 specification, and a claim
  about `rmcp` in the source of the pinned version, before you build on it.
- **A safety rule needs a test that fails without it.** Watch it fail first.
- **Keep the core closed.** A new feature does not edit `mcpref-core` or another feature's crate. Start
  with `just new feature NAME`.
- **Leave the template's crates as they are.** A crate whose name starts like `mcpref-core` came from the template,
  also when this project does not use it. Do not edit, rename, or remove one. Put this project's code in the
  crates that have the project's name. `template.toml` records each of these crates, and `just check` fails
  when one differs from it. Do not edit the record.
- **Take a newer version of the template with the skill `update-template`.** It works on a branch, and runs
  `scripts/update-template.mjs`, which replaces the template's crates and nothing else.
- **Log no private text.** No arguments, content, or credentials, at any level.
- **No credentials** in the repository, configuration, fixtures, or output.

## Gates

| Command | Use |
|---|---|
| `just check` | Before every commit |
| `just gate` | Before a release. It adds the slow checks |

The `justfile` names each crate that the checks build, with `-p`. `just new feature NAME` adds its crate there.
If you add a crate by hand, add `-p` and its name to each of those lines too. Otherwise no check builds the
crate, and its tests never run.

When behavior changes, its page changes in the same commit.
