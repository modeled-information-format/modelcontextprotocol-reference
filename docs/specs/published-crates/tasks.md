---
id: bcd69149-67af-42a7-a1b4-703fb99921e1
type: procedural
created: '2027-01-02T02:20:00Z'
modified: '2027-01-02T02:20:00Z'
namespace: specs/mcp-server
title: "Tasks: generated projects use published crates"
description: "Phased checklist to transition generated projects from copied template crates to published crates.io dependencies."
tags:
  - specs
  - mcp
  - template
  - publishing
  - tasks
temporal:
  '@type': TemporalMetadata
  validFrom: '2027-01-02T02:20:00Z'
  recordedAt: '2027-01-02T02:20:00Z'
relationships:
  - type: relates-to
    target: /specs/published-crates/requirements.md
  - type: relates-to
    target: /specs/published-crates/design.md
---

# Tasks: generated projects use published crates

Numbers in parentheses cite [requirements](requirements.md). The [design](design.md) gives the implementation details.

## Phase 1: Decision and plan

- [x] 1.1 Write ADR-018 and mark ADR-014 as superseded. List ADR-018 and the spec in `docs/README.md`.
- [x] 1.2 Write `docs/specs/published-crates/{requirements,design,tasks}.md` as MIF documents.

## Phase 2: Manifests and publish script

- [x] 2.1 Remove `publish = false` from the 23 reusable `crates/mcpref-*/Cargo.toml` manifests while keeping
  `publish = false` on `mcpref`, `mcpref-conformance`, `mcpref-custom`, and `mcpref-custom-events`. (1.1, 1.2)
- [x] 2.2 Simplify `scripts/publish-crates.sh` to publish directly without staging/stripping `publish = false`, keeping
  topological ordering, sparse-index skip checks, and HTTP 429 retry handling. (1.4)

## Phase 3: Template generator, scripts, and coverage

- [x] 3.1 Extract `build(own)` with a unit test in `crates/mcpref/src/lib.rs` (and minimal register coverage in
  `mcpref-custom` / `mcpref-custom-events`) so minimal generated projects meet 90% coverage. (2.7)
- [x] 3.2 Update `template/setup.mjs` to remove all `crates/mcpref-*` folders from generated projects, rewrite kept
  `mcpref-*` workspace dependencies to version-only crates.io dependencies, drop `template.toml`, and keep
  `--workspace` in `justfile`. (2.1 to 2.6)
- [x] 3.3 Remove `scripts/check-template-crates.mjs` and `scripts/update-template.mjs`, and remove
  `check-template-crates.mjs` from `justfile`. (2.5, 2.6)
- [x] 3.4 Update `scripts/features.mjs` to support `mcpref-server` as either a workspace member or a crates.io
  dependency. (3.1, 3.2)
- [x] 3.5 Update `scripts/new.mjs` to resolve `mcpref-core` / `mcpref-server` metadata via `cargo metadata` and ensure
  required workspace dependencies exist when adding a feature in a generated project. (3.3, 3.4)

## Phase 4: Documentation, skill, and template checks

- [x] 4.1 Rewrite `docs/how-to/update-from-the-template.md` and
  `template/project/.claude/skills/update-template/SKILL.md` around Cargo version bumps and `cargo update`. (4.1, 4.2)
- [x] 4.2 Update `template/project/AGENTS.md`, `template/project/README.md`, `README.md`, `AGENTS.md`, `CHANGELOG.md`,
  `docs/explanation/how-the-server-is-built.md`, `docs/how-to/create-a-project.md`, `docs/how-to/add-a-feature.md`,
  and `docs/reference/template-names.md`. (4.3)
- [x] 4.3 Update `scripts/check-template.sh` to verify generated projects have no `crates/mcpref-*` folders, no
  `template.toml`, and pull `mcpref-*` through Cargo. (4.4)

## Phase 5: Verification

- [x] 5.1 Run `just check` and validate modified/new MIF documents with `mif-mcp`. (1.3, 4.3)
- [x] 5.2 Run `just gate` (passed on PR #95, commit `f7324d8`) and verify generated projects resolve `mcpref-*` via Cargo. (2.1 to 2.7, 3.1 to 3.4, 4.4)
