---
title: "Private, with local checks, until it is ready to be public"
description: "The repository stays private with GitHub Actions off. just check on the developer's computer is the gate. Workflows are written now and start only when the owner makes the repository public."
type: adr
category: security
tags:
  - ci
  - process
status: accepted
created: 2026-12-28
updated: 2026-12-31
author: project owner
project: modelcontextprotocol-reference
related:
  - ADR-015-three-levels-of-checks.md
---

# ADR-005: Private, with local checks, until it is ready to be public

## Status

Accepted

## Context

### Background and Problem Statement

The project is not ready for the public. The owner wants no workflow runs until it is, but wants the workflows to exist.

## Decision Drivers

### Primary Decision Drivers

1. **No runs while private.** The owner asked for none.
2. **Still checked.** Every change needs a gate that can fail.

### Secondary Decision Drivers

1. **Ready to publish.** Going public should not need new workflows.

## Considered Options

### Option 1: Local checks, workflows written but off (chosen)

**Description**: `just check` before each commit, and `just gate` at the end of each phase.

**Advantages**:

- No cost, and one command for people and workflows alike.

**Disadvantages**:

- Nothing stops a person from skipping it.

**Risk Assessment**:

- **Technical Risk**: Medium. Mistakes in workflows show only when they first run.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 2: Run workflows from the start

**Description**: The usual setup.

**Advantages**:

- Checks run without being asked.

**Disadvantages**:

- Uses paid minutes in a private repository.

**Disqualifying Factor**: The owner asked for no runs.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

Actions is off in the repository's settings, and each workflow job is skipped while the repository is private. `actionlint` and the pin check keep the workflow files correct.

## Consequences

### Positive

1. The same command is the gate now and later.

### Negative

1. The workflows have never run, so the first public run may show mistakes.
2. The gate depends on people running it.

### Neutral

1. None.

## Decision Outcome

Met when the repository's settings show Actions as off, and `just check` includes `actionlint` and the pin check.

## Related Decisions

- None.

## Links

- [Requirements 8.1 and 8.5](../specs/reference-server/requirements.md#8-quality)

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
| `just check` includes `actionlint` and the pin check | `justfile` | `scripts-lint` | compliant |
| Actions is off | None | The repository's settings, read on this day | compliant |

**Summary:** The settings and the task runner follow the decision.

**Action Required:** None.
