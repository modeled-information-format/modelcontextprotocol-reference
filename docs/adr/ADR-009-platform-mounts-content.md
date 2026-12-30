---
title: "The platform mounts the content"
description: "The server reads prompts, resources, and skills from a folder that the platform mounts from an OCI image. It never downloads content itself."
type: adr
category: architecture
tags:
  - content
  - security
status: accepted
created: 2026-12-29
updated: 2026-12-29
author: project owner
project: modelcontextprotocol-reference
related:
  - ADR-010-stop-on-bad-content.md
---

# ADR-009: The platform mounts the content

## Status

Accepted

## Context

### Background and Problem Statement

An operator wants to ship prompts, resources, and skills apart from the server, so that each can be signed, approved, and rolled back. Something has to fetch the image that holds them and make its files readable.

## Decision Drivers

### Primary Decision Drivers

1. **Little to attack.** The server SHALL hold no registry credentials and no code that unpacks archives.
2. **Read-only.** WHEN the content folder is read-only, THE server SHALL still work.

### Secondary Decision Drivers

1. **The same everywhere.** A developer uses a plain folder with the same program.

## Considered Options

### Option 1: The platform mounts it (chosen)

**Description**: Kubernetes or Docker fetches the image, checks its digest, and mounts it as a read-only folder.

**Advantages**:

- No network access, credentials, or archive code in the server.
- A plain folder works for development.

**Disadvantages**:

- It needs Kubernetes 1.31 or later, or a Docker Engine that can mount images.
- New content needs a new container.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 2: The server downloads it

**Description**: The server gets the address of an image, and fetches it from the registry when it starts.

**Advantages**:

- It works on any platform.

**Disadvantages**:

- The server needs registry credentials, network access, and code that unpacks files from outside.

**Disqualifying Factor**: It adds the kind of code and credentials that the `scratch` image is meant to leave out.

**Risk Assessment**:

- **Technical Risk**: High.
- **Schedule Risk**: Medium.
- **Ecosystem Risk**: Medium.

## Decision

The operator mounts the content, and gives the server the path of the folder. `mcpref-content` reads that folder once, when the server starts, and never writes to it. It refuses symbolic links, special files, and hidden files.

## Consequences

### Positive

1. The server needs no network access for its content.
2. The platform checks the digest, so the content is what was approved.

### Negative

1. A Kubernetes ConfigMap cannot be used as it is, because it mounts its files as symbolic links.
2. All content is held in memory.

### Neutral

1. None.

## Decision Outcome

Met when the tests in `crates/mcpref-content/tests/read.rs` pass, and no crate that reads content depends on an HTTP client.

## Related Decisions

- [ADR-010](ADR-010-stop-on-bad-content.md)

## Links

- [Requirements 5.1 to 5.6](../specs/reference-server/requirements.md#5-content-mounted-from-oci)

## More Information

- **Date:** 2026-12-29
- **Source:** D10 in the design, which the owner accepted on 2026-12-28. It was derived from D7. The refusal of hidden files was added while building task 2.1.

## Audit

### 2026-12-29

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| Links, special files, and hidden files are refused | `crates/mcpref-content/src/read.rs` | `check_name`, `serve` | compliant |
| The crate has no dependencies | `crates/mcpref-content/Cargo.toml` | The whole file | compliant |

**Summary:** The code so far follows the decision.

**Action Required:** None.

### 2026-12-29, after the documentation audit

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| No crate that reads content depends on an HTTP client | `crates/mcpref-content/Cargo.toml`, `crates/mcpref-resources/Cargo.toml`, `crates/mcpref-prompts/Cargo.toml`, `crates/mcpref-skills/Cargo.toml` | `[dependencies]` | compliant |

**Summary:** The crates for resources, prompts, and skills came later, and follow the decision too.

**Action Required:** None.
