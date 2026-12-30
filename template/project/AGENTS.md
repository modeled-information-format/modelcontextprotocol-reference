# AGENTS.md

Guidance for coding agents in this repository.

## What this is

A Model Context Protocol (MCP) server in Rust. Read `README.md`, then `docs/README.md`.

## Layout

| Path | Holds |
|---|---|
| `crates/` | One crate for each feature. `mcpref-server` is the program |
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
- **Log no private text.** No arguments, content, or credentials, at any level.
- **No credentials** in the repository, configuration, fixtures, or output.

## Gates

| Command | Use |
|---|---|
| `just check` | Before every commit |
| `just gate` | Before a release. It adds the slow checks |

When behavior changes, its page changes in the same commit.
