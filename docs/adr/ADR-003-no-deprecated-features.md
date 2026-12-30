---
title: "No deprecated features or older protocol versions"
description: "The template leaves out Roots, Sampling, Logging, and every protocol version before 2026-07-28. Many clients cannot use it yet, and four conformance scenarios fail by design."
type: adr
category: api
tags:
  - scope
  - compatibility
status: accepted
created: 2026-12-28
updated: 2026-12-29
author: project owner
project: modelcontextprotocol-reference
related:
  - ADR-002-core-and-official-extensions.md
---

# ADR-003: No deprecated features or older protocol versions

## Status

Accepted

## Context

### Background and Problem Statement

Revision 2026-07-28 removed the `initialize` handshake and deprecated Roots, Sampling, and Logging. Supporting older clients means keeping a second way to connect.

## Decision Drivers

### Primary Decision Drivers

1. **Less to attack and maintain.** Two protocol lifecycles double what has to be tested.
2. **A clean example.** New servers should not start with features that are going away.

### Secondary Decision Drivers

1. **Reach.** Clients that support only older revisions exist.

## Considered Options

### Option 1: 2026-07-28 only, without deprecated features (chosen)

**Description**: One lifecycle, with no state between requests.

**Advantages**:

- The server keeps no session.
- Less code and fewer tests.

**Disadvantages**:

- Many clients cannot connect yet.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: High for now. It depends on clients catching up.

### Option 2: Also support older versions

**Description**: Accept `initialize` as well.

**Advantages**:

- Works with today's clients.

**Disadvantages**:

- Two lifecycles, and session state.

**Disqualifying Factor**: The owner chose to leave it out.

**Risk Assessment**:

- **Technical Risk**: Medium. Sessions bring state back.
- **Schedule Risk**: Medium.
- **Ecosystem Risk**: Low.

## Decision

The server supports 2026-07-28 only. It refuses `initialize` and names the version it supports. It never offers Roots, Sampling, or Logging.

## Consequences

### Positive

1. The server is simpler and keeps no protocol state.

### Negative

1. A client that knows only an older revision cannot use the server.
2. Four of the 37 scenarios that the conformance suite requires fail, because they need Sampling or Roots.

### Neutral

1. None.

## Decision Outcome

Met when a test sends `initialize` and other older requests, and each one is refused.

## Related Decisions

- [ADR-002](ADR-002-core-and-official-extensions.md)

## Links

- [Changes in 2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28/changelog)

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
| `initialize` is refused | `crates/mcpref-core/tests/server.rs` | `initialize_is_refused_and_the_supported_version_is_named` | compliant |
| Another version is refused | `crates/mcpref-core/tests/server.rs` | `another_version_is_refused_and_the_supported_one_is_named` | compliant |

**Summary:** Older clients get an error that names the supported version.

**Action Required:** None.
