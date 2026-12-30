---
title: "No change is made without an audit record"
description: "A tool that writes runs only after its first audit record is on disk. When a record cannot be written, changes stop until it can, while tools that only read go on."
type: adr
category: security
tags:
  - audit
  - safety
status: accepted
created: 2026-12-28
updated: 2026-12-28
author: project owner
project: modelcontextprotocol-reference
related: []
---

# ADR-006: No change is made without an audit record

## Status

Accepted

## Context

### Background and Problem Statement

A tool that writes can change real data. If the audit log is full or broken, the server can go on without a record, or stop making changes.

## Decision Drivers

### Primary Decision Drivers

1. **No unrecorded change.** A log with gaps cannot be trusted.

### Secondary Decision Drivers

1. **Keep serving.** Tools that only read should not stop.

## Considered Options

### Option 1: Refuse the change (chosen)

**Description**: Write a record first. If that fails, or an earlier outcome is still unwritten, refuse.

**Advantages**:

- Every change has a record.

**Disadvantages**:

- A full disk stops changes.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 2: Go on without a record

**Description**: Log a warning and make the change.

**Advantages**:

- Changes never stop.

**Disadvantages**:

- Changes can be missing from the log.

**Disqualifying Factor**: The log would no longer show what happened.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

`AuditLog::begin` writes the first record and returns a `Change` only if that worked. The `Change` writes the outcome when it is finished or dropped. An outcome that cannot be written is kept, and is written before the next change starts.

## Consequences

### Positive

1. Each change has a first record, whatever happens later.

### Negative

1. A full disk stops every tool that writes.
2. An outcome that is still waiting is lost if the program is stopped. The first record remains.

### Neutral

1. None.

## Decision Outcome

Met when the tests in `crates/mcpref-core/tests/audit.rs` pass.

## Related Decisions

- None.

## Links

- [Requirement 9.3](../specs/reference-server/requirements.md#9-logs-and-telemetry)

## More Information

- **Date:** 2026-12-28
- **Source:** Derived from requirement 9.3. The plan that holds it was approved by the owner on 2026-12-28.

## Audit

### 2026-12-28

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| A failed first record refuses the change | `crates/mcpref-core/tests/audit.rs` | `a_change_is_refused_when_its_first_record_fails` | compliant |
| A failed outcome stops later changes | `crates/mcpref-core/tests/audit.rs` | `a_failed_second_record_stops_changes_until_it_is_written` | compliant |

**Summary:** The audit log follows the decision. No tool uses it yet.

**Action Required:** Check again when tools that write exist.

### 2026-12-29

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| A call that writes gets both records | `crates/mcpref-tools/tests/calls.rs` | `each_change_has_a_second_record_however_it_ends` | compliant |

**Summary:** Tools that write exist now, and use the audit log.

**Action Required:** None.
