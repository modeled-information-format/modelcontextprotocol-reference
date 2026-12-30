---
title: "Rust, built on rmcp"
description: "The template is written in Rust on rmcp, the official SDK, because it has to run from a scratch container and serve skills that are mounted from OCI images."
type: adr
category: architecture
tags:
  - rust
  - rmcp
  - container
status: accepted
created: 2026-12-28
updated: 2026-12-29
author: project owner
project: modelcontextprotocol-reference
related:
  - ADR-002-core-and-official-extensions.md
---

# ADR-001: Rust, built on rmcp

## Status

Accepted

## Context

### Background and Problem Statement

The template needs a compiled language, a container with nothing in it but the program, and good support for skills mounted as files. The language decides everything after it, and changing it means starting again.

## Decision Drivers

### Primary Decision Drivers

1. **Runs from `scratch`.** The program has to be one static file.
2. **Skills from a folder.** The official SDK has to serve them, or we have to write that ourselves.

### Secondary Decision Drivers

1. **Memory safety.** The server handles input from clients that it does not trust.

## Considered Options

### Option 1: Rust with `rmcp` (chosen)

**Description**: The official Rust SDK, with this project's crates around it.

**Advantages**:

- `rmcp` has a skill catalog that reads a folder, and support for tasks.
- Cargo features leave unused crates out of the program.

**Disadvantages**:

- Builds are slower than in Go.
- `rmcp` changes often.

**Risk Assessment**:

- **Technical Risk**: Medium. Its version is pinned exactly, because its interface moves.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low. It is an official SDK.

### Option 2: Go with the official Go SDK

**Description**: A static Go program.

**Advantages**:

- Fast builds, and an easy static program.

**Disadvantages**:

- Leaving features out of the program needs build tags.

**Disqualifying Factor**: Rust fits better once skills are mounted as folders and features are chosen as crates.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low. It is an official SDK.

### Option 3: C# with ahead-of-time compilation

**Description**: A native .NET program.

**Advantages**:

- An official SDK.

**Disadvantages**:

- Ahead-of-time compilation limits which libraries can be used.

**Disqualifying Factor**: It offers nothing here that Rust and Go lack.

**Risk Assessment**:

- **Technical Risk**: Medium. Some libraries do not support it.
- **Schedule Risk**: Medium.
- **Ecosystem Risk**: Low.

## Decision

The template is written in Rust, uses `rmcp` for the protocol, and never repeats what `rmcp` does.

## Consequences

### Positive

1. The program is small, static, and has no runtime to patch.
2. Features become crates that can be left out.

### Negative

1. Contributors need to know Rust.
2. Each `rmcp` update has to be checked against our own safety rules.

### Neutral

1. None.

## Decision Outcome

Met when `just container` runs the server from a `scratch` image as a user that is not root.

## Related Decisions

- [ADR-002](ADR-002-core-and-official-extensions.md)

## Links

- [rmcp](https://github.com/modelcontextprotocol/rust-sdk)
- [MCP SDKs](https://modelcontextprotocol.io/docs/sdk)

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
| The program runs from a `scratch` image as a user that is not root | `scripts/container.sh` | The whole file | compliant |

**Summary:** The image is checked for x86-64 and ARM64.

**Action Required:** None.

### 2026-12-29, after the documentation audit

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| Folders of skills are read here, and not by `rmcp` | `crates/mcpref-skills/src` | The whole folder | compliant |
| `Origin` is checked here, at every path | `crates/mcpref-http/src/routes.rs` | The whole file | compliant |

**Summary:** "Never repeats" has two exceptions, where a rule of this project needs more than `rmcp` does.

**Action Required:** None.
