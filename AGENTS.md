# AGENTS.md

Guidance for coding agents in this repository.

## What this is

A template for Model Context Protocol (MCP) servers in Rust. Developers generate their own
server from it and keep only the features they need. Read `README.md`, then `docs/README.md`.

## Layout

| Path | Holds |
|---|---|
| `crates/` | One crate for each feature. A generated project keeps each one that it gets with its `mcpref-` name and its files. Only the program's crate, `mcpref`, and the two `custom` crates take the project's name, and only they hold a project's choices |
| `docs/specs/reference-server/` | The accepted requirements, design, and tasks |
| `docs/adr/` | Decision records |
| `scripts/` | What the task runner and the workflows run |
| `content/` | Sample files to serve |
| `evaluation/` | Questions and files that test the server with a model |
| `template/` | What `cargo generate` runs, and the files that only a generated project has |

## Rules

- **Follow the plan.** Each change cites the requirements it meets. If a rule in the plan is wrong,
  correct the plan in the same pull request and say so.
- **Check the source first.** Confirm a claim about MCP in the 2026-07-28 specification, and a claim
  about `rmcp` in the source of the pinned version, before you build on it.
- **A safety rule needs a test that fails without it.** Watch it fail first.
- **Keep the core closed.** A new feature does not edit `mcpref-core` or another feature's crate.
- **Log no private text.** No arguments, content, or credentials, at any level.
- **Never commit to `main`.** Branch, verify, then open a pull request.
- **No credentials** in the repository, configuration, fixtures, or output.
- **No real content in fixtures.** Everything there is invented.

## Gates

Run `just check` before every commit and report the real result. GitHub Actions is off while the
repository is private, so nothing else will catch a mistake.

| Command | Use |
|---|---|
| `just check` | Before every commit |
| `just gate` | At the end of a phase. It adds the slow checks |

## Documentation

Diátaxis under `docs/`. Decisions are Structured MADR records under `docs/adr/`. When behavior
changes, its page changes in the same commit.

Write each page with the [mif-docs](https://mif-spec.dev/mif-docs-plugin/) skill for its kind, such as
`diataxis-how-to`. Its header follows MIF, the Modeled Information Format: give a new page an `id` of its own, and name in
`relationships` the pages that it links to. `just docs-lint` checks both. Generated projects get the pages without these headers.
