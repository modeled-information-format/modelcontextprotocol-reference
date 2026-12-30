---
title: "A script sets up a generated project"
description: "The cargo-generate hook writes the answers to files and runs one Node script, which checks them and does the work, because a hook cannot read a file."
type: adr
category: architecture
tags:
  - template
  - security
status: accepted
created: 2026-12-28
updated: 2026-12-29
author: project owner
project: modelcontextprotocol-reference
related:
  - ADR-004-cargo-generate.md
---

# ADR-008: A script sets up a generated project

## Status

Accepted

## Context

### Background and Problem Statement

The plan said that a hook script renames the crates and removes what was not chosen. A hook of `cargo-generate` 0.26.1 can write, rename, and delete files, but it cannot read one, so it cannot change a part of a file. It can run a command, after the developer agrees. It joins the command and its arguments into one line for the shell.

## Decision Drivers

### Primary Decision Drivers

1. **Stay a normal project.** The template has to compile without being generated.
2. **No answer runs as code.** WHEN an answer holds a quote or a dollar sign, THE template SHALL treat it as text.

### Secondary Decision Drivers

1. **Few questions.** Each extra question slows the developer down.

## Considered Options

### Option 1: One script, with answers in files (chosen)

**Description**: The hook writes each answer to a file and always runs the same command.

**Advantages**:

- The template stays a normal project.
- No answer reaches the shell.
- The script can be tested.

**Disadvantages**:

- The developer has to agree to one command, or pass `--allow-commands`.
- It needs Node.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 2: Fill in marks in the files

**Description**: The usual way with `cargo-generate`.

**Advantages**:

- No command to agree to.

**Disadvantages**:

- The template would not compile, and workflows use the same marks.

**Disqualifying Factor**: It breaks requirement 1.4.

**Risk Assessment**:

- **Technical Risk**: Medium.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

`template/hook.rhai` writes the answers and runs `node template/setup.mjs`. The script checks every answer first, then removes the features that were not chosen, renames the crates, and formats the result.

## Consequences

### Positive

1. A project has no trace of a feature that was not chosen.

### Negative

1. The developer sees one question about a command, which they have to trust.

### Neutral

1. None.

## Decision Outcome

Met when `scripts/check-template.sh` passes. It generates three projects, one with a description full of marks that mean something to a shell.

## Related Decisions

- [ADR-004](ADR-004-cargo-generate.md)

## Links

- [Requirements 1.1 to 1.4](../specs/reference-server/requirements.md#1-template)
- [ADR-004](ADR-004-cargo-generate.md)

## More Information

- **Date:** 2026-12-28
- **Source:** Chosen while building task 1.6. The owner decided to use `cargo-generate` on 2026-12-28; this record changes only how the hook works. The owner agreed to it on 2026-12-28.

## Audit

### 2026-12-28

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| No answer reaches the shell | `template/hook.rhai` | The whole file | compliant |
| Three projects pass their own checks | `scripts/check-template.sh` | The whole file | compliant |

**Summary:** The hook and the script follow the decision.

**Action Required:** None.

### 2026-12-29

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| Five projects pass their own checks | `scripts/check-template.sh` | The whole file | compliant |

**Summary:** The script now generates five projects, two more than when this was decided.

**Action Required:** None.
