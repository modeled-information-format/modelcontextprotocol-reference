---
title: "The core and every Stable or Beta official extension"
description: "The template covers the server side of the 2026-07-28 specification and every official extension at the Stable or Beta stage, each of which can be left out."
type: adr
category: architecture
tags:
  - scope
  - extensions
status: accepted
created: 2026-12-28
updated: 2026-12-28
author: project owner
project: modelcontextprotocol-reference
related:
  - ADR-001-rust-on-rmcp.md
  - ADR-003-no-deprecated-features.md
---

# ADR-002: The core and every Stable or Beta official extension

## Status

Accepted

## Context

### Background and Problem Statement

The owner asked for the full specification. MCP also has official extensions at different stages, so the word full needs a boundary.

## Decision Drivers

### Primary Decision Drivers

1. **Complete.** A developer should not have to write an official feature.
2. **Stable enough.** Experimental work changes too much to build on.

### Secondary Decision Drivers

1. **Optional.** Nobody should carry a feature they do not use.

## Considered Options

### Option 1: Core, Stable, and Beta (chosen)

**Description**: Tasks, Skills, Events, Server Cards, Apps, and the two authorization extensions.

**Advantages**:

- Everything official that is likely to last.

**Disadvantages**:

- Beta extensions can still change.

**Risk Assessment**:

- **Technical Risk**: Medium. We write Events and Server Cards ourselves.
- **Schedule Risk**: Medium. It is the most work.
- **Ecosystem Risk**: Medium. Beta extensions can change.

### Option 2: Core only

**Description**: The specification with no extensions.

**Advantages**:

- Much less work.

**Disadvantages**:

- No skills or tasks.

**Disqualifying Factor**: The owner needs skills.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 3: Core and Stable only

**Description**: Leaves out what is in Beta.

**Advantages**:

- Fewer changes later.

**Disadvantages**:

- No skills, tasks, or events.

**Disqualifying Factor**: Skills are in Beta.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

The template covers the core specification and Tasks, Skills, Apps, Events, Server Cards, OAuth Client Credentials, and Enterprise-Managed Authorization. No extension is on by default.

## Consequences

### Positive

1. One template covers what the official documents describe.

### Negative

1. A change to a Beta extension means work here.
2. The conformance suite has no scenarios for Events or Server Cards, so we test those ourselves.

### Neutral

1. None.

## Decision Outcome

Met when a traceability page maps each rule for a server to a test, a reason it does not apply, or an accepted gap.

## Related Decisions

- [ADR-001](ADR-001-rust-on-rmcp.md)
- [ADR-003](ADR-003-no-deprecated-features.md)

## Links

- [MCP extensions](https://modelcontextprotocol.io/extensions/overview)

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
| Each rule for a server has a test, a reason, or an accepted gap | `docs/specs/reference-server/specification-rules.md`, `docs/specs/reference-server/extension-rules.md` | The whole files | compliant |

**Summary:** Both pages exist, and `just check` compares them with the tests.

**Action Required:** None.
