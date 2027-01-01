---
title: "Run-time mounting over HTTP for a server with one copy"
description: "The option --single-instance is the operator's word that one copy of the program serves the clients. With it, and with authorization, a client may mount an artifact at run time over HTTP."
type: adr
category: architecture
tags:
  - content
  - security
  - http
status: accepted
created: 2026-12-31
updated: 2026-12-31
author: project owner
project: modelcontextprotocol-reference
technologies:
  - mcp
  - http
related:
  - ADR-013-clients-mount-artifacts-at-run-time.md
  - ADR-006-no-change-without-audit-record.md
---

# ADR-016: Run-time mounting over HTTP for a server with one copy

## Status

Accepted. This record amends [ADR-013](ADR-013-clients-mount-artifacts-at-run-time.md): it settles how the server
knows that a transport does not serve one client from several copies of the program.

## Context

### Background and Problem Statement

[ADR-013](ADR-013-clients-mount-artifacts-at-run-time.md) lets a client mount an artifact at run time. It refuses
the switch where several copies of the program serve one client, because a mount lives in one process only. It
allows HTTP when authorization is set up.

The program cannot see how many copies run. Over HTTP a load balancer may stand in front of many copies, and
each copy looks the same from inside. So the program treated HTTP as always shared, and the tools ran over
`stdio` only.

### Current Limitations

1. A server over HTTP cannot offer the two tools, although ADR-013 allows it with authorization.
2. The rule that a caller over HTTP needs the scope for writing could not be reached, and had no test.

## Decision Drivers

### Primary Decision Drivers

1. **Nothing is guessed.** THE server SHALL NOT decide by itself that it is the only copy.
2. **Off unless stated.** WHEN the operator has not stated that one copy runs, THE server SHALL refuse run-time
   mounting over HTTP.
3. **Every caller is known.** IF run-time mounting is turned on over HTTP without authorization, THEN THE server
   SHALL refuse to start.

### Secondary Decision Drivers

1. **The core stays closed.** The rule is in the file that joins the feature to the program.
2. **Fits a container.** The statement can come from a variable.

## Considered Options

### Option 1: An option by which the operator states it (chosen)

**Description**: `--single-instance`, with a variable, is the operator's word that one copy serves the clients.

**Advantages**:

- The operator is the only one who knows how the program is deployed.
- It needs no change in the core or in the HTTP crate.

**Disadvantages**:

- The program cannot check the statement. An operator who gives it and runs two copies gets a mount that some
  requests see and others do not.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 2: The copies share the mounts

**Description**: Each copy tells the others of a mount, or all read a common store.

**Advantages**:

- Run-time mounting works with many copies.

**Disadvantages**:

- It needs a store or a channel between the copies, which this template does not have.
- Each copy must load and check the artifact, and one may fail where another succeeds.

**Risk Assessment**:

- **Technical Risk**: High.
- **Schedule Risk**: High.
- **Ecosystem Risk**: Medium.

### Option 3: HTTP stays refused

**Description**: The tools run over `stdio` only.

**Advantages**:

- Nothing new.

**Disadvantages**:

- A part of ADR-013 stays without effect, and the owner ordered that this limit goes before the release.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

Option 1.

- The option `--single-instance`, with the variable `MCPREF_SINGLE_INSTANCE`, states that one copy of the program
  serves the clients. The variable takes a yes or a no. Any other word stops the server.
- Over a transport that copies can share, `--allow-runtime-mounts` is refused without the statement.
- With the statement, `--allow-runtime-mounts` over HTTP also needs authorization: an issuer is named. Without
  one the server refuses to start, also when `--allow-no-authorization` is given.
- The scope for tools that change something then keeps a caller from the two tools, as ADR-013 decided.
- The statement changes nothing else. Over `stdio` it has no effect.

## Consequences

### Positive

1. A server over HTTP can offer the two tools to callers with the scope for writing.
2. The rule for the scope is reached, and has a test.

### Negative

1. The server trusts a statement that it cannot check. With two copies and the statement, a client sees a mount
   in one request and not in the next.
2. A mount is still lost when the process ends, so a restart behind the same address removes it.

### Neutral

1. Without the statement, a server over HTTP behaves as before.

## Decision Outcome

Met when these hold:

- A test over HTTP without the statement finds the refusal, and the refusal names the option.
- A test with the statement and without an issuer finds the refusal.
- A test with both mounts an artifact with a token that has the scope for writing, and a second caller lists it.
- A test with a token without that scope is refused, and nothing is mounted.

Mitigations:

- For the first negative consequence, the pages say that the statement must be true, and what happens when it is
  not.

## Related Decisions

- [ADR-013](ADR-013-clients-mount-artifacts-at-run-time.md), which this record amends. Its decision stands.
- [ADR-006](ADR-006-no-change-without-audit-record.md): each mount over HTTP has an audit record with its caller.

## Links

- [Requirements](../specs/content-oci/requirements.md)
- [Design](../specs/content-oci/design.md)

## More Information

- **Date:** 2026-12-31
- **Source:** The owner's words of 2026-12-31 on the known limits: "before the release of this, these must be
  fixed. Apply the recommendation to each item." The recommendation for this limit was that the operator states
  that one copy runs.

## Audit

### 2026-12-31

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| The statement and the two refusals | `crates/mcpref-server/src/features/content_oci.rs` | `shared` | Compliant |
| A test for each point of the outcome | `crates/mcpref-server/tests/runtime_http.rs` | `runtime_http` | Compliant |

**Summary:** The option exists, and the four tests of the outcome pass.

**Action Required:** None.
