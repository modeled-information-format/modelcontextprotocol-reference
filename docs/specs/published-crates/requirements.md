---
id: 4e8e63ee-9f1c-4535-abe1-1074fb28670b
type: semantic
created: '2027-01-02T02:20:00Z'
modified: '2027-01-02T02:20:00Z'
namespace: specs/mcp-server
title: "Requirements: generated projects use published crates"
description: "What generation, scripts, manifests, and documentation must do so generated projects pull mcpref-* crates from crates.io."
tags:
  - specs
  - mcp
  - template
  - publishing
  - requirements
temporal:
  '@type': TemporalMetadata
  validFrom: '2027-01-02T02:20:00Z'
  recordedAt: '2027-01-02T02:20:00Z'
relationships:
  - type: relates-to
    target: /specs/published-crates/design.md
  - type: relates-to
    target: /specs/published-crates/tasks.md
---

# Requirements: generated projects use published crates

With the 23 reusable `mcpref-*` crates published on crates.io, projects generated from this template no longer copy
template crate source folders. They declare `mcpref-*` as versioned Cargo dependencies instead.

[ADR-018](../../adr/ADR-018-generated-projects-use-published-crates.md) records the decision and supersedes
[ADR-014](../../adr/ADR-014-template-crates-are-immutable.md). The [design](design.md) says how each requirement is
met, and [tasks](tasks.md) sequences the work.

## 1. Upstream repository manifests and publishing

*As the template maintainer, I want the 23 reusable crates in this repository to be directly publishable while keeping
project-only and harness crates unpublishable.*

- 1.1 THE 23 reusable `mcpref-*` crate manifests in this repository SHALL omit `publish = false`.
- 1.2 THE four non-reusable crates (`mcpref`, `mcpref-conformance`, `mcpref-custom`, and `mcpref-custom-events`) SHALL
  keep `publish = false`.
- 1.3 THE template repository itself SHALL keep `crates/mcpref-*` as local workspace members with both `path` and
  `version` in root `Cargo.toml`, and SHALL pass `just check`.
- 1.4 `scripts/publish-crates.sh` SHALL publish the publishable `mcpref-*` crates in topological dependency order,
  skip versions already present in the crates.io sparse index, and handle HTTP 429 rate limits without needing to
  rewrite `publish = false`.

## 2. Generated project layout

*As a developer generating a server, I want my project to hold only my own crates and pull the template's crates
through Cargo, so my repository stays small and clean.*

- 2.1 WHEN a project is generated, THE project SHALL contain no `crates/mcpref-*` folders.
- 2.2 WHEN a project is generated, `crates/` SHALL contain only `<name>`, `<name>-custom` (when `tools` is chosen),
  and `<name>-custom-events` (when `events` is chosen).
- 2.3 WHEN a project is generated, its root `Cargo.toml` SHALL list only the project's own crates in `members`, and
  SHALL declare `mcpref-*` workspace dependencies by `version` with no `path`.
- 2.4 WHEN a feature is not chosen during generation, THE generated project SHALL NOT list that feature's `mcpref-*`
  crate in `Cargo.toml` and SHALL NOT compile or download it.
- 2.5 WHEN a project is generated, THE project SHALL NOT contain `template.toml`, `scripts/check-template-crates.mjs`,
  or `scripts/update-template.mjs`.
- 2.6 WHEN a project is generated, its `justfile` SHALL run workspace checks directly with `--workspace` (without
  rewriting `--workspace` into per-crate `-p` lists) and SHALL NOT call `scripts/check-template-crates.mjs`.
- 2.7 WHEN `just coverage` runs in any generated project (including a minimal `stdio`-only project), THE project's own
  tests SHALL achieve at least 90% line coverage.

## 3. Registry-aware project scripts

*As a developer in a generated project, I want `just features` and `just new` to work when `mcpref-*` crates come from
crates.io instead of local folders.*

- 3.1 WHEN `node scripts/features.mjs` runs in a generated project, IT SHALL test every feature combination of the
  program crate without assuming `mcpref-server` is a workspace member, and SHALL verify via `cargo tree` that no
  unchosen `mcpref-*` crate (and no archive crate when `content-oci` is off) is compiled into the program.
- 3.2 WHEN `node scripts/features.mjs` runs in this template repository, IT SHALL continue to lint and test both
  `mcpref` and `mcpref-server`.
- 3.3 WHEN `just new feature NAME` runs in a generated project, `scripts/new.mjs` SHALL validate reserved protocol
  methods and reserved server feature names even though `crates/mcpref-core` and `crates/mcpref-server` are not on disk.
- 3.4 WHEN `just new feature NAME` runs in a generated project (including one without `tools` or `events`),
  `scripts/new.mjs` SHALL ensure `Cargo.toml` has every workspace dependency the new feature crate inherits
  (`mcpref-core`, `rmcp`, `serde_json`, `tokio`).

## 4. Updates and documentation

*As a developer or agent maintaining a generated project, I want clear instructions to update `mcpref-*` crates through
Cargo.*

- 4.1 `docs/how-to/update-from-the-template.md` SHALL document updating a generated project by raising the `mcpref-*`
  version in `Cargo.toml`, running `cargo update`, resolving breaking changes from the changelog, and running
  `just check`.
- 4.2 `template/project/.claude/skills/update-template/SKILL.md` SHALL guide an agent through the Cargo-based update on
  a branch without referencing `template.toml` or `scripts/update-template.mjs`.
- 4.3 `template/project/AGENTS.md`, `template/project/README.md`, `README.md`, `AGENTS.md`, `CHANGELOG.md`,
  `docs/explanation/how-the-server-is-built.md`, `docs/how-to/create-a-project.md`, `docs/how-to/add-a-feature.md`,
  and `docs/reference/template-names.md` SHALL accurately describe crates.io dependencies with no stale references to
  `template.toml` or copied `crates/mcpref-*` folders in generated projects.
- 4.4 `scripts/check-template.sh` SHALL verify generated projects have no `crates/mcpref-*` folders, no `template.toml`,
  no `path =` for `mcpref-*`, pass `just new` and `just features`, and pass their checks.
