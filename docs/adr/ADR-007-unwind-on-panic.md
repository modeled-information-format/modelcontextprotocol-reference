---
title: "The release build unwinds on a panic"
description: "A panic in one tool call ends that call and not the server, so the release build unwinds, unlike the owner's usual setting of abort."
type: adr
category: architecture
tags:
  - panic
  - tools
status: accepted
created: 2026-12-28
updated: 2026-12-28
author: project owner
project: modelcontextprotocol-reference
related: []
---

# ADR-007: The release build unwinds on a panic

## Status

Accepted

## Context

### Background and Problem Statement

Rust can end the whole program on a panic, or unwind so that the program can go on. The owner's Rust standard uses `abort`, which makes a smaller program. This server runs tools that other people write, and one fault would end every client's connection.

## Decision Drivers

### Primary Decision Drivers

1. **Keep serving.** WHEN a tool panics, THE server SHALL answer that call with an error and go on with the others.

### Secondary Decision Drivers

1. **Small program.** `abort` leaves out the unwinding code.

## Considered Options

### Option 1: Unwind (chosen)

**Description**: Each call runs as a task of its own, and a panic ends only that task.

**Advantages**:

- One faulty tool cannot stop the server.
- The audit log still gets its second record.

**Disadvantages**:

- The program is a little larger.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 2: Abort

**Description**: The owner's usual setting.

**Advantages**:

- Smaller program.

**Disadvantages**:

- Any panic ends the server for every client.

**Disqualifying Factor**: It breaks requirement 10.6.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

The root `Cargo.toml` sets `panic = "unwind"` for the release profile. The tool registry runs each call in its own task and reports a panic as an error without its message.

## Consequences

### Positive

1. A mistake in one tool stays there.

### Negative

1. The setting differs from the owner's other Rust projects, so a copied `Cargo.toml` would undo it.

### Neutral

1. None.

## Decision Outcome

Met when `a_tool_that_goes_wrong_does_not_stop_the_others` in `crates/mcpref-tools/tests/calls.rs` passes and the release profile says `unwind`.

## Related Decisions

- None.

## Links

- [Requirement 10.6](../specs/reference-server/requirements.md#10-extending-the-server)

## More Information

- **Date:** 2026-12-28
- **Source:** Derived from requirement 10.6. The plan that holds it was approved by the owner on 2026-12-28.

## Audit

### 2026-12-28

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| A panic ends only its own call | `crates/mcpref-tools/tests/calls.rs` | `a_tool_that_goes_wrong_does_not_stop_the_others` | compliant |
| The release build unwinds | `Cargo.toml` | `[profile.release]` | compliant |

**Summary:** The registry and the release profile follow the decision.

**Action Required:** None.
