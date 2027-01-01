---
title: "A client may mount an artifact at run time, within the operator's limits"
description: "A switch that starts off lets an allowed client add or remove an artifact's domain while the server runs. The operator's allowlist and the checks of ADR-011 apply to every request."
type: adr
category: architecture
tags:
  - content
  - security
  - tools
status: accepted
created: 2026-12-31
updated: 2026-12-31
author: project owner
project: modelcontextprotocol-reference
technologies:
  - oci
  - mcp
related:
  - ADR-011-feature-loads-artifacts-named-by-argument.md
  - ADR-012-operator-maps-artifact-content.md
  - ADR-006-no-change-without-audit-record.md
  - ADR-016-run-time-mounting-over-http-for-a-server-with-one-copy.md
---

# ADR-013: A client may mount an artifact at run time, within the operator's limits

## Status

Accepted. [ADR-016](ADR-016-run-time-mounting-over-http-for-a-server-with-one-copy.md) amends this record: the operator states that one
copy of the program runs, and only then may a client mount over HTTP.

## Context

### Background and Problem Statement

With [ADR-011](ADR-011-feature-loads-artifacts-named-by-argument.md), content is fixed when the server starts.
The owner wants a client to name an artifact in a request, so that the server adds its domain while it runs.
That lets a client bring in a skill pack for one piece of work without a new container.

### Current Limitations

1. Content is read once, at start-up. To change it, the operator replaces the container.
2. A request that makes the server load something from outside is a way to attack it: the caller could name any
   source, fill the memory, or replace trusted content.
3. A provider can report that the lists of prompts and resources changed. The core's `Change` type has no entry
   for the list of skills.

## Decision Drivers

### Primary Decision Drivers

1. **The operator sets the limits.** THE server SHALL load at run time only a source that the operator's
   allowlist covers.
2. **Off unless asked for.** WHEN the operator has not turned run-time mounting on, THE server SHALL NOT offer it.
3. **Every change is recorded.** WHEN a mount is added or removed, THE server SHALL write an audit record
   ([ADR-006](ADR-006-no-change-without-audit-record.md)).
4. **Start-up content is safe.** A request SHALL NOT change or remove a mount that the operator gave at start-up.

### Secondary Decision Drivers

1. **Clients learn of it.** A client with a subscription hears that the lists changed.
2. **No new protocol.** Use what MCP has.

## Considered Options

### Option 1: Two tools, behind a switch and an allowlist (chosen)

**Description**: The feature adds the tools `mount_artifact` and `unmount_artifact`. They exist only when the
operator turns them on, and they accept only sources on the operator's allowlist.

**Advantages**:

- Tools already have authorization, audit records, time limits, and size limits from the core.
- A client needs nothing new.

**Disadvantages**:

- A model can call the tool, so the allowlist is the only thing between a prompt injection and a new skill.

**Risk Assessment**:

- **Technical Risk**: Medium.
- **Schedule Risk**: Medium.
- **Ecosystem Risk**: Low.

### Option 2: The operator reloads the configuration

**Description**: The server reads its mounts file again on a signal. No client can ask.

**Advantages**:

- Only the operator can change content.

**Disadvantages**:

- It does not do what the owner asked for: a client names the artifact.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 3: No mounting at run time

**Description**: Content stays fixed at start-up.

**Advantages**:

- Nothing new to attack.

**Disadvantages**:

- The owner put run-time mounting in scope.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

Option 1.

### Turning it on

- The option `--allow-runtime-mounts`, with the variable `MCPREF_ALLOW_RUNTIME_MOUNTS`, turns the two tools on.
  Without it, the tools are not in the list.
- The option needs an allowlist: `--runtime-source PREFIX`, which may be given many times. A prefix is a registry
  with a repository path, or a folder that holds layouts. An empty allowlist is refused.
- IF the transport serves one client from several copies of the program, THEN the server refuses to start with
  this option. A mount at run time lives in one process only.

### Who may ask

- Over HTTP, the caller needs the scope for tools that change something, which the option for the write scope
  names today. The server refuses to start with run-time mounting over HTTP when no authorization is set up.
- Over stdio, the client is the operator's own program, and the switch is enough.

### What a request may do

- `mount_artifact` takes a `source` with a digest, a `domain`, and optionally a `path` and a `kind`. These are the
  keys of [ADR-012](ADR-012-operator-maps-artifact-content.md), without `key`.
- Every check of ADR-011 and ADR-012 applies. The source must also start with a prefix of the allowlist.
- WHEN the operator named a signature key at start-up, an artifact without a valid signature under that key is
  refused. A request cannot name a key.
- A domain that exists is refused. A request cannot replace a mount.
- `unmount_artifact` takes a `domain`. It refuses a domain that the operator gave at start-up.
- The limits on the count of mounts, the files, and the size apply to the sum of all mounts.
- A request that fails changes nothing.

### What is recorded and told

- Both tools write. Each call gives an audit record with the caller, the domain, the digest, and the result.
- After a change, the feature reports the lists that changed, so that `subscriptions/listen` passes it on.
- Mounts made at run time are lost when the process ends. The answer of `mount_artifact` says so.

### What the design must settle

- How a client learns that the list of skills changed. If the core has no way, the gap is reported to the owner
  before the phase starts, because a new feature does not edit `mcpref-core`.

## Consequences

### Positive

1. A client can bring in a skill pack without a new container.
2. The operator still decides which sources exist, who may ask, and how much may be loaded.
3. Every change has an audit record.

### Negative

1. The content of a running server is no longer what its start-up arguments say. The audit log tells what was added.
2. A caller with the scope can fill the limits, and so keep others from mounting.
3. A server with several copies cannot use it.
4. A model that reads hostile text may ask for a mount. The allowlist and the signature key limit what that can load.

### Neutral

1. This phase is the last. The feature is complete for start-up mounts without it.

## Decision Outcome

Met when these hold:

- Without the switch, a test finds neither tool in `tools/list`.
- A test for each refusal fails without it: a source off the allowlist, a domain that exists, a start-up domain
  in `unmount_artifact`, a missing scope, and a missing signature when a key is named.
- A test shows the audit record of a mount and of a refusal.
- A test with a subscription receives the list change.

## Related Decisions

- [ADR-011](ADR-011-feature-loads-artifacts-named-by-argument.md)
- [ADR-012](ADR-012-operator-maps-artifact-content.md)
- [ADR-006](ADR-006-no-change-without-audit-record.md)
- [ADR-016](ADR-016-run-time-mounting-over-http-for-a-server-with-one-copy.md), which amends this record

## Links

- [Requirements](../specs/content-oci/requirements.md)
- [Design](../specs/content-oci/design.md)

## More Information

- **Date:** 2026-12-31
- **Source:** The owner's answer on 2026-12-31 that mounting at run time is in scope. The owner accepted the switch, the
  allowlist, the use of the write scope, and the refusal for several copies with this record.
- **Accepted:** by the owner on 2026-12-31, with the choices that the record names.

## Audit

### 2026-12-31

**Status:** Pending

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| No code exists yet | None | None | pending |

**Summary:** The decision is recorded before any code.

**Action Required:** Audit again when phase 4 of the [tasks](../specs/content-oci/tasks.md) is done.
