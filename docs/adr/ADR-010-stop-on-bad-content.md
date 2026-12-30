---
title: "The server stops when content is bad"
description: "If any content cannot be served, the server does not start, and names each file and reason. An option lets it start without that content."
type: adr
category: architecture
tags:
  - content
  - reliability
status: accepted
created: 2026-12-29
updated: 2026-12-29
author: project owner
project: modelcontextprotocol-reference
related:
  - ADR-009-platform-mounts-content.md
---

# ADR-010: The server stops when content is bad

## Status

Accepted

## Context

### Background and Problem Statement

Mounted content can have mistakes: a prompt with a broken header, a symbolic link, or a folder with a misspelled name. The server has to do something when it finds one.

## Decision Drivers

### Primary Decision Drivers

1. **No silent gaps.** IF any content cannot be served, THEN THE server SHALL refuse to start and name each file and reason.
2. **One round of corrections.** The operator SHALL see all the mistakes at once.

### Secondary Decision Drivers

1. **A way out.** An operator can still start the server when one bad file must not stop everything.

## Considered Options

### Option 1: Stop, with an option to go on (chosen)

**Description**: The server reads everything, lists every mistake, and stops. With the option, it leaves out the bad content and logs how much.

**Advantages**:

- A mistake is found when the content is deployed, not when a user misses a prompt.
- A platform that starts the new version before it stops the old one keeps the old one.

**Disadvantages**:

- One bad file stops the whole server, unless the option is given.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 2: Skip and warn

**Description**: The server leaves out what it cannot read, and writes a warning to the log.

**Advantages**:

- The server always starts.

**Disadvantages**:

- A missing prompt or skill looks the same as one that was never there, and nobody reads the warning.

**Disqualifying Factor**: It hides mistakes from the people who could correct them.

**Risk Assessment**:

- **Technical Risk**: Medium.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

The server reads all content before it serves anything. Each fault is collected with its file and reason. If there is one, the server stops with a problem that lists them all. An option lets the server start without the bad content, and then the log says how many files of each kind were left out.

## Consequences

### Positive

1. What is mounted is what is served, or the server does not run.

### Negative

1. Content for a feature that is not built in also stops the server.

### Neutral

1. None.

## Decision Outcome

Met when a test gives the server one of each kind of bad content, and the problem names every file. The option and the problem come with task 2.2.

## Related Decisions

- [ADR-009](ADR-009-platform-mounts-content.md)

## Links

- [Requirement 5.4](../specs/reference-server/requirements.md#5-content-mounted-from-oci)
- [ADR-009](ADR-009-platform-mounts-content.md)

## More Information

- **Date:** 2026-12-29
- **Source:** D11 in the design, which the owner accepted on 2026-12-28. It was derived from requirement 5.4.

## Audit

### 2026-12-29

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| Every fault is collected, not only the first | `crates/mcpref-content/src/read.rs` | `Reading` | compliant |

**Summary:** The code so far follows the decision.

**Action Required:** None.

### 2026-12-29, after the feature was built

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| The problem names every bad file | `crates/mcpref-server/tests/content.rs` | `one_start_names_every_bad_file` | compliant |
| An option starts the server without them | `crates/mcpref-server/tests/content.rs` | `an_option_starts_the_server_without_the_bad_files` | compliant |

**Summary:** The test that the decision asks for exists.

**Action Required:** None.
