---
id: 8d32be8c-57e0-44bc-bd25-8a7ce90a444a
type: semantic
created: '2027-01-02T02:20:00Z'
modified: '2027-01-02T02:20:00Z'
namespace: specs/mcp-server
title: "Design: generated projects use published crates"
description: "How manifests, template/setup.mjs, scripts/features.mjs, scripts/new.mjs, scripts/check-template.sh, and docs change to consume mcpref-* from crates.io."
tags:
  - specs
  - mcp
  - template
  - publishing
  - design
temporal:
  '@type': TemporalMetadata
  validFrom: '2027-01-02T02:20:00Z'
  recordedAt: '2027-01-02T02:20:00Z'
relationships:
  - type: relates-to
    target: /specs/published-crates/requirements.md
  - type: relates-to
    target: /specs/published-crates/tasks.md
---

# Design: generated projects use published crates

This document describes how each requirement in [requirements](requirements.md) is met. [tasks](tasks.md) sequences
the work.

## 1. Upstream manifests and publishing (1.1 to 1.4)

- Remove `publish = false` from the 23 reusable `crates/mcpref-*/Cargo.toml` manifests.
- Keep `publish = false` in `crates/mcpref/Cargo.toml`, `crates/mcpref-conformance/Cargo.toml`,
  `crates/mcpref-custom/Cargo.toml`, and `crates/mcpref-custom-events/Cargo.toml`.
- Keep `[workspace.dependencies.mcpref-*]` entries with both `path` and `version` in root `Cargo.toml` so this
  repository develops and tests against local source while Cargo strips `path` during `cargo publish`.
- Simplify `scripts/publish-crates.sh` so it runs directly against the workspace (no temporary copy or `sed` removal
  of `publish = false`), while preserving topological ordering, crates.io sparse-index skip checks, HTTP 429
  rate-limit wait-and-retry, `--dry-run`, `--allow-dirty`, and interactive confirmation.

## 2. Generated project layout (2.1 to 2.7)

### Removing copied template crates

In `template/setup.mjs`:

1. Read `crates/mcpref-server/Cargo.toml` features and fixed token names from `crates/mcpref-*` *before* deleting
   those directories.
2. Delete every folder in `crates/` that is not in `OWN` (`mcpref`, `mcpref-custom`, `mcpref-custom-events`), plus
   remove `mcpref-custom` / `mcpref-custom-events` when `tools` / `events` are not chosen.
3. Rewrite root `Cargo.toml`:
   - `members` contains only the remaining project crates (`crates/<name>`, and optionally `crates/<name>-custom` and
     `crates/<name>-custom-events`).
   - `[workspace.dependencies.mcpref-*]` tables: drop every `mcpref-*` crate not directly referenced by a remaining
     project crate, and strip `path = "..."` from the kept `mcpref-*` tables (`mcpref-server`, and as needed
     `mcpref-core`, `mcpref-tools`, `mcpref-events`, `mcpref-testkit`). Keep `default-features = false` on
     `mcpref-server` and `version = "<template version>"` on all kept `mcpref-*` entries.
   - `[workspace.dependencies]`: keep only shared crates referenced by the remaining project crates.
   - Keep `path` on the project's own crates (`<name>-custom`, `<name>-custom-events`).
4. Do not write `template.toml`. Remove `scripts/check-template-crates.mjs` and `scripts/update-template.mjs` from the
   repository completely (they are no longer needed in either the template or generated projects).
5. Remove `node scripts/check-template-crates.mjs` from `justfile` (`docs-lint`), and stop rewriting `--workspace`
   into `-p` lists in `template/setup.mjs`: in a generated project, the workspace contains only the project's own
   crates, so `--workspace` and `cargo fmt --all` target only the project's code.
6. Run `cargo update --workspace` (trying `--offline` first, then online) to resolve `mcpref-*` from crates.io and
   regenerate `Cargo.lock`.

### Coverage in minimal generated projects (2.7)

With `crates/mcpref-*` no longer in a generated project's workspace, `just coverage` measures only the project's own
crates (`crates/<name>`, plus `-custom` / `-custom-events` if chosen). In a minimal `stdio`-only project, `OWN` is
empty, so the `.fold` closure in `crates/<name>/src/lib.rs` would otherwise go unexecuted (dropping line coverage to
87.5%).

Extract `fn build(own: &[fn(App) -> App]) -> App` in `crates/mcpref/src/lib.rs` with a unit test exercising a non-empty
slice, and add unit tests in `crates/mcpref-custom/src/lib.rs` and `crates/mcpref-custom-events/src/lib.rs` calling
`register`. Combined with `crates/mcpref/tests/program.rs`, every generated feature combination reaches 100% line
coverage under `cargo llvm-cov --workspace --all-features --fail-under-lines 90`.

## 3. Registry-aware scripts (3.1 to 3.4)

### `scripts/features.mjs` (3.1, 3.2)

Previously `scripts/features.mjs` ran `cargo metadata --no-deps` and assumed `mcpref-server` was a workspace member.

- Query `cargo metadata --format-version 1` (with resolved dependencies) to locate `program` (workspace default
  member with a `bin` target) and `server` (`mcpref-server`, whether it is a workspace member or a crates.io package).
- Track `workspaceMembers = new Set(metadata.workspace_members)` and `isServerLocal = workspaceMembers.has(server.id)`.
- When `isServerLocal` is true (this template repository), keep running `cargo clippy` and `cargo test` with both
  `-p program` and `-p server`.
- When `isServerLocal` is false (a generated project), run `cargo clippy` and `cargo test` with `-p program` only.
- Track `tracked = new Set(metadata.packages.filter((p) => workspaceMembers.has(p.id) || p.name.startsWith(prefix)).map((p) => p.name))` so `cargo tree` still verifies that only the expected `mcpref-*` crates and custom crates are compiled into the binary for every feature set, and that archive crates are absent when `content-oci` is off.

### `scripts/new.mjs` (3.3, 3.4)

Previously `scripts/new.mjs` read `crates/${kit}-core/src/server.rs` (for `TAKEN`) and `crates/${kit}-server/Cargo.toml`
(for `[features]`) directly from disk.

- Resolve the `manifest_path` of `${kit}-core` and `${kit}-server` via `cargo metadata --format-version 1` (works
  identically for local workspace crates and crates.io packages unpacked in `$CARGO_HOME/registry/src/...`), with a
  fallback to `crates/${kit}-*` if present.
- When `just new feature NAME` creates a new crate, ensure root `Cargo.toml` contains `[workspace.dependencies]`
  entries for `${kit}-core`, `rmcp`, `serde_json`, and `tokio` (inheriting the exact versions resolved in
  `cargo metadata` if any were pruned during generation, so `my-smallest` or `web-only` can add a feature cleanly).
- Since generated projects now use `--workspace` in `justfile`, `scripts/new.mjs` no longer needs to rewrite `-p`
  flags in `justfile` (only updates `-p` if present, keeping backward compatibility).

## 4. Updates, docs, and verification (4.1 to 4.4)

- Rewrite `docs/how-to/update-from-the-template.md` and `template/project/.claude/skills/update-template/SKILL.md`
  around updating `mcpref-*` versions in `Cargo.toml`, running `cargo update`, reviewing breaking entries in the
  template changelog, repairing project crates, and running `just check`.
- Update `template/project/AGENTS.md`, `template/project/README.md`, `README.md`, `AGENTS.md`, `CHANGELOG.md`,
  `docs/explanation/how-the-server-is-built.md`, `docs/how-to/create-a-project.md`, `docs/how-to/add-a-feature.md`,
  and `docs/reference/template-names.md` to reflect Cargo-managed crates.io dependencies.
- Update `scripts/check-template.sh`:
  - Remove `check_record` and `check_update` (for `template.toml` and `update-template.mjs`).
  - Assert that generated projects contain zero `crates/mcpref-*` folders, no `template.toml`, and no `path =` under
    `[workspace.dependencies.mcpref-*]`.
  - Keep verifying that `my-smallest` compiles only `mcpref-core`, `mcpref-server`, and `mcpref-stdio` (via
    `cargo tree`), that `just new tool` / `just new feature` work, that `just coverage` passes, and that all five
    generated projects pass their checks.

## Decision log

| # | Decision | Basis |
|---|---|---|
| D1 | Generated projects pull `mcpref-*` from crates.io; this repo keeps `crates/mcpref-*` as upstream source (ADR-018 supersedes ADR-014) | Owner (2027-01-02) |
| D2 | Remove `publish = false` from the 23 reusable crates; keep it on `mcpref`, `mcpref-conformance`, `mcpref-custom`, `mcpref-custom-events` | Owner (2027-01-02) |
| D3 | Remove `template.toml`, `scripts/check-template-crates.mjs`, and `scripts/update-template.mjs`; rewrite update guide and skill around Cargo updates | Owner (2027-01-02) |
| D4 | Write spec (`docs/specs/published-crates/`) + ADR-018 before implementation | Owner (2027-01-02) |
| D5 | Resolve `mcpref-core` and `mcpref-server` manifest paths via `cargo metadata` in `scripts/new.mjs` and `scripts/features.mjs` | Derived from 3.1 to 3.4 |
| D6 | Extract `build(own)` with a unit test in `crates/mcpref/src/lib.rs` and register tests in `mcpref-custom` / `mcpref-custom-events` so minimal generated projects meet 90% coverage | Derived from 2.7 |
