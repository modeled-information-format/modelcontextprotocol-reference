# AGENTS.md

Guidance for coding agents in this repository.

## What this is

A Model Context Protocol (MCP) server in Rust. Read `README.md`, then `docs/README.md`.

## Layout

| Path | Holds |
|---|---|
| `crates/` | This project's own crates: `crates/mcpref` (the program, its choices, and its features), plus any crates for its own tools, events, and extensions. The upstream `mcpref-*` crates come from crates.io via `Cargo.toml` |
| `docs/` | How-to and reference pages |
| `scripts/` | What the task runner and the workflows run |
<!-- only: content -->
| `content/` | Files to serve |
<!-- end: content -->

## Rules

- **Check the source first.** Confirm a claim about MCP in the 2026-07-28 specification, and a claim
  about `rmcp` in the source of the pinned version, before you build on it.
- **A safety rule needs a test that fails without it.** Watch it fail first.
- **Keep the core closed.** Do not fork or copy `mcpref-core` into this project. Start a new feature with
  `just new feature NAME`.
- **Take a newer version of the template crates with the skill `update-template`.** It works on a branch,
  bumps the `mcpref-*` versions in `Cargo.toml`, runs `cargo update`, and verifies with `just check`.
- **Log no private text.** No arguments, content, or credentials, at any level.
- **No credentials** in the repository, configuration, fixtures, or output.

## Gates

Run `just gate` once on the finished work, before it merges to `main`. Nothing else is required. Report
the real result.

The three commands are tools. Each holds the one before it. The CI workflow runs `just gate` too.

| Command | Holds | Limit |
|---|---|---|
| `just check` | The format, the lints, the tests without the examples in the documentation, and the form of the pages and the scripts | 2 minutes |
| `just gate` | `check`, then coverage, the minimum Rust version, the licences, the examples in the documentation, the documentation build, and two feature sets: no feature, and all of them | 15 minutes |
| `just release` | `gate`, then every feature alone, and the container for both processors | None |

- **After a failure, do not start again from the top.** Fix it, then run the failed step, every step whose input
  the fix touched, and those that had not run yet. Each step is a recipe, such as `just coverage`. If you cannot
  tell what a step reads, run it. Report which steps ran on which commit.
- **Run one long level at a time on a computer, and keep the build folder between runs.** A new build folder
  compiles everything again.
- **A check that breaks its level's limit** is made faster or moves up a level. `gate` and `release` print the time
  of each step, and `just --time check` does so for `check`.

When behavior changes, its page changes in the same commit.
