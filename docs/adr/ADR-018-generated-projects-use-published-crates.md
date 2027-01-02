---
title: "Generated projects depend on published crates from crates.io"
description: "Generated projects contain only their own crates and pull the template's mcpref-* crates from crates.io by version. This supersedes ADR-014."
type: adr
category: architecture
tags:
  - template
  - publishing
  - dependencies
  - updates
status: accepted
created: 2027-01-02
updated: 2027-01-02
author: project owner
project: modelcontextprotocol-reference
related:
  - ADR-004-cargo-generate.md
  - ADR-008-script-sets-up-a-project.md
  - ADR-014-template-crates-are-immutable.md
---

# ADR-018: Generated projects depend on published crates from crates.io

## Status

Accepted. The owner chose this approach on 2027-01-02 after publishing the 23 reusable `mcpref-*` crates to crates.io. This record supersedes [ADR-014](ADR-014-template-crates-are-immutable.md).

## Context

### Background and Problem Statement

[ADR-014](ADR-014-template-crates-are-immutable.md) kept every template crate as copied source inside each generated project, with `template.toml`, `scripts/check-template-crates.mjs`, and `scripts/update-template.mjs` to protect and replace those folders. That record chose copied source (Option 1) over published crates (Option 3) only because the repository was private and no crates were published yet.

The 23 reusable `mcpref-*` crates are now published on crates.io. Continuing to copy 23 source folders into every generated project carries unnecessary source, lockfile dependencies for unchosen features, a custom digest verifier, per-crate `-p` rewrites in `justfile`, and a manual clone-and-copy update flow.

## Decision Drivers

### Primary Decision Drivers

1. **Cargo-managed updates.** WHEN the template publishes a newer crate version, A generated project SHALL take the update by raising the `mcpref-*` version in `Cargo.toml` and running `cargo update`.
2. **Only what was chosen.** WHEN a feature is not chosen during generation, THE generated project SHALL NOT contain that feature's source or download its crate.
3. **Clean project workspace.** A generated project's `crates/` folder SHALL hold only the project's own crates, so workspace commands such as `cargo test --workspace` and `cargo fmt --all` apply directly without `-p` rewrites.
4. **Upstream source stays in this repository.** THIS repository SHALL remain the single source of the 23 reusable `mcpref-*` crates and continue to build and test them from local paths.

### Secondary Decision Drivers

1. **Less custom tooling.** Removing `template.toml`, `scripts/check-template-crates.mjs`, and `scripts/update-template.mjs` removes custom update machinery that Cargo already provides.
2. **First-class publishing.** Removing `publish = false` from the 23 reusable crates aligns their manifests with their published state.

## Considered Options

### Option 1: Generated projects depend on published crates from crates.io (chosen)

**Description**: `template/setup.mjs` deletes all `crates/mcpref-*` folders from a generated project and rewrites the generated workspace `Cargo.toml` so the project's own crates depend on `mcpref-*` by version from crates.io. This repository keeps `crates/mcpref-*` as local workspace members and removes `publish = false` from the 23 reusable crates. `template.toml`, `scripts/check-template-crates.mjs`, and `scripts/update-template.mjs` are removed.

**Advantages**:

- Generated projects hold only their own crates (`<name>`, `<name>-custom`, `<name>-custom-events`).
- Cargo downloads and locks only the `mcpref-*` crates needed by the chosen features.
- Updates are standard `Cargo.toml` version bumps plus `cargo update`.
- `justfile` in generated projects uses `--workspace` directly without `-p` rewrites.

**Disadvantages**:

- Generating or updating a project requires crates.io (or a populated Cargo cache) to hold the template's version.
- Testing unpublished template crate changes in `scripts/check-template.sh` must resolve against published versions or an explicit Cargo override.
- `scripts/new.mjs` and `scripts/features.mjs` can no longer assume `crates/mcpref-core` or `crates/mcpref-server` exist as workspace folders in a generated project.

**Risk Assessment**:

- **Technical Risk**: Low. ADR-014 already inverted the dependency graph so `mcpref-server` does not depend on project crates, and all 23 crates are already published on crates.io.
- **Schedule Risk**: Low. Most changes are removals and simplifications in `template/setup.mjs`, scripts, and docs.
- **Ecosystem Risk**: Low. Crate names on crates.io are already claimed and published.

### Option 2: Keep copied immutable crates (ADR-014)

**Description**: Continue copying all 23 `crates/mcpref-*` folders into generated projects and managing updates with `template.toml` and `scripts/update-template.mjs`.

**Advantages**:

- Works completely offline for unpublished local template commits.

**Disadvantages**:

- Duplicates 23 crates into every generated project even though they are now on crates.io.
- Maintains custom digest verification, custom copy-based updates, and `-p` `justfile` rewrites.

**Disqualifying Factor**: The owner published the `mcpref-*` crates specifically so generated projects pull them through Cargo.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Medium. Users expect published Rust libraries to be consumed through `Cargo.toml`.

### Option 3: Split `crates/mcpref-*` into a separate repository

**Description**: Move the 23 library crates into another repository and make this template repository itself depend on crates.io.

**Advantages**:

- Separates library releases from template releases.

**Disadvantages**:

- Splits conformance tests, feature tests, and docs from the code they test, increasing coordination overhead.

**Disqualifying Factor**: The owner chose to keep this repository as the upstream source of the `mcpref-*` crates.

**Risk Assessment**:

- **Technical Risk**: Medium.
- **Schedule Risk**: Medium.
- **Ecosystem Risk**: Low.

## Decision

Generated projects depend on the published `mcpref-*` crates from crates.io, and hold no copied template crate source.

1. **No copied template crates.** `template/setup.mjs` removes all 23 `crates/mcpref-*` folders from generated projects, leaving only `<name>`, `<name>-custom` (when `tools` is chosen), and `<name>-custom-events` (when `events` is chosen).
2. **Versioned dependencies.** In a generated project's root `Cargo.toml`, `mcpref-*` workspace dependencies use `version = "<template version>"` with no `path`, and only the `mcpref-*` crates imported by the project's crates remain in `[workspace.dependencies]`.
3. **Publishable manifests.** In this repository, `publish = false` is removed from the 23 reusable `mcpref-*` crates and kept on `mcpref`, `mcpref-conformance`, `mcpref-custom`, and `mcpref-custom-events`. `scripts/publish-crates.sh` publishes the workspace crates directly (handling crates.io rate limits and already-published versions) without needing to strip `publish = false`.
4. **No custom crate tracking.** `template.toml`, `scripts/check-template-crates.mjs`, and `scripts/update-template.mjs` are removed. Generated projects keep `--workspace` in `justfile`.
5. **Registry-aware scripts.** `scripts/features.mjs` and `scripts/new.mjs` work both inside this repository (where `mcpref-core` and `mcpref-server` are workspace members) and inside generated projects (where they come from crates.io).
6. **Cargo-based updates.** `docs/how-to/update-from-the-template.md` and `template/project/.claude/skills/update-template/SKILL.md` guide updates by bumping the `mcpref-*` version in `Cargo.toml`, running `cargo update`, repairing breaking changes, and running `just check`.

This supersedes [ADR-014](ADR-014-template-crates-are-immutable.md) and restores the driver of [ADR-004](ADR-004-cargo-generate.md) that unchosen crates are absent from generated projects.

## Consequences

### Positive

1. Generated projects are small and contain only the owner's crates.
2. Cargo downloads and compiles only the `mcpref-*` crates enabled by chosen features.
3. Taking a template fix is a standard Cargo version update.
4. Generated projects use `justfile` workspace commands directly without `-p` rewrites.

### Negative

1. Generating a project requires network access to crates.io (or a populated local Cargo cache) containing the template's published crate version.
2. `scripts/check-template.sh` depends on crates.io (or an explicit `[patch.crates-io]` during local verification) when resolving `mcpref-*`.
3. Publishing a breaking change to `mcpref-server` or `mcpref-core` now follows crates.io SemVer and immutability rules.

### Neutral

1. The fixed `mcpref-*` crate names remain in `Cargo.toml`, `Cargo.lock`, and Rust `use` statements in generated projects.

## Decision Outcome

Met when these hold:

- `just check` passes in this repository with `publish = false` removed from the 23 reusable crates and with `scripts/check-template-crates.mjs` and `scripts/update-template.mjs` removed.
- `scripts/check-template.sh` verifies that generated projects contain zero `crates/mcpref-*` folders, zero `path =` entries for `mcpref-*`, no `template.toml`, pull `mcpref-*` through Cargo, pass `just new` and `just features`, and pass their own `just check` and `just coverage`.

## Related Decisions

- [ADR-014](ADR-014-template-crates-are-immutable.md), which this record supersedes
- [ADR-004](ADR-004-cargo-generate.md), whose "only what was chosen" driver is restored
- [ADR-008](ADR-008-script-sets-up-a-project.md), which still governs `template/setup.mjs`

## Links

- [Requirements: published crates](../specs/published-crates/requirements.md)
- [Design: published crates](../specs/published-crates/design.md)
- [Tasks: published crates](../specs/published-crates/tasks.md)

## More Information

- **Date:** 2027-01-02
- **Source:** Owner's decisions on 2027-01-02 after publishing all 23 reusable `mcpref-*` crates to crates.io: generated projects pull from crates.io, this repo keeps upstream source, remove `publish = false` on the 23 published crates, remove `template.toml` and copy-update scripts, and rewrite the update guide and skill around Cargo updates.

## Audit

### 2027-01-02

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| Reusable crates omit `publish = false`; 4 non-reusable crates retain it | `crates/*/Cargo.toml`, `scripts/check-publishable.sh` | `just gate` | Compliant |
| Generated projects contain zero `crates/mcpref-*`, no `template.toml`, and resolve `mcpref-*` via Cargo | `template/setup.mjs`, `scripts/check-template.sh` | `check-template.sh` | Compliant |
| Full `just gate` passed (10m 6s) and PR #95 merged to `main` (`9763d54`) | `justfile` | `just gate` | Compliant |

**Summary:** Implementation merged in PR #95 with `just gate` passing and all MIF/ADR audits clean.

**Action Required:** None.
