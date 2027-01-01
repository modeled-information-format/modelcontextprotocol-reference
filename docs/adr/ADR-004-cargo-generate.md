---
title: "Projects are created with cargo-generate"
description: "Developers create a server from the template with cargo-generate, which asks for a name and the features to keep. Later fixes to the template do not reach projects that exist."
type: adr
category: architecture
tags:
  - template
  - tooling
status: accepted
created: 2026-12-28
updated: 2027-01-01
author: project owner
project: modelcontextprotocol-reference
related:
  - ADR-008-script-sets-up-a-project.md
  - ADR-014-template-crates-are-immutable.md
---

# ADR-004: Projects are created with cargo-generate

## Status

Accepted. [ADR-014](ADR-014-template-crates-are-immutable.md) amends this record: a project now keeps every crate of the
template unchanged, also those that were not chosen, and a script brings later fixes of those crates into it.

## Context

### Background and Problem Statement

A developer has to turn this repository into a project of their own, with another name and only some of the crates.

## Decision Drivers

### Primary Decision Drivers

1. **Asks which features to keep.** Crates that were not chosen have to be gone, not only switched off.
2. **Known to Rust developers.** It should not need another language's tools.

### Secondary Decision Drivers

1. **Later fixes.** It would help if a project could take them.

## Considered Options

### Option 1: `cargo-generate` (chosen)

**Description**: A Cargo command that copies the template and runs a hook script.

**Advantages**:

- Rust developers know it.
- It can remove crates by the answers given.

**Disadvantages**:

- It cannot update a project later.

**Risk Assessment**:

- **Technical Risk**: Medium. Its normal placeholders would stop the template from compiling, so a hook script does the renaming.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 2: Copier

**Description**: A Python tool that can update a project later.

**Advantages**:

- Later fixes can be pulled in.

**Disadvantages**:

- Needs Python.

**Disqualifying Factor**: The owner preferred the Rust tool.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 3: GitHub's template button

**Description**: Copies the repository as it is.

**Advantages**:

- Nothing to install.

**Disadvantages**:

- It asks nothing and removes nothing.

**Disqualifying Factor**: The developer would have to delete crates by hand.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

`cargo generate` creates projects. A hook script checks the answers, renames the crates, and removes what was not chosen.

## Consequences

### Positive

1. The template stays an ordinary project that compiles and can be tested.

### Negative

1. A project does not receive later fixes. The README says so.

### Neutral

1. None.

## Decision Outcome

Met when `just template` generates three projects and each one passes its own checks with no edits.

## Related Decisions

- [ADR-008](ADR-008-script-sets-up-a-project.md)
- [ADR-014](ADR-014-template-crates-are-immutable.md), which amends this record

## Links

- [cargo-generate](https://github.com/cargo-generate/cargo-generate)

## More Information

- **Date:** 2026-12-28
- **Source:** The owner's decision on 2026-12-28.

## Audit

### 2026-12-28

**Status:** Pending

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| Not built yet | None | None | Not assessed |

**Summary:** Only the workspace and the server's identity exist.

**Action Required:** Check again when the test named above exists.

### 2026-12-29

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| Generated projects pass their own checks with no edits | `scripts/check-template.sh` | The whole file | compliant |

**Summary:** The script generates five projects, two more than the decision asks for.

**Action Required:** None.

### 2026-12-29, after the documentation audit

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| Generation needs Node | `template/setup.mjs` | The whole file | compliant |

**Summary:** Since ADR-008, generation needs Node as well, against the driver that asks for no other language's tools.

**Action Required:** None.
