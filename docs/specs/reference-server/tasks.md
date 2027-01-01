---
id: 0bc90ab5-94c6-4958-97f2-f8bc341d3092
type: procedural
created: '2026-12-29T13:22:30Z'
modified: '2027-01-01T02:04:00Z'
namespace: specs/mcp-server
title: "Tasks: MCP reference server template"
description: "Six phases, each with a gate."
tags:
  - specs
  - mcp
  - tasks
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /specs/reference-server/design.md
---

# Tasks: MCP reference server template

Each phase is one stack of pull requests. Each numbered item is one pull request, lowest first,
and holds its own tests and documentation. It also settles the parts that "Settled when built" in
[`design.md`](design.md) gives it. A task is ticked when its work is on `main`.

Every phase ends with the same gate:

1. `just gate` passes on the top of the stack.
2. `health-review` runs on the phase, with a pass limit from the owner, and the owner closes it.
3. The owner approves the merge.
4. `just release` passes on the commit to be released, when the pull request of the release is created. Its result
   is in that pull request. Then, separately, the owner approves the version tag.

Each commit of a pull request passes `just check`. `just gate` runs once before the stack is published, and never
inside a loop of fixes ([ADR-015](../../adr/ADR-015-three-levels-of-checks.md)).

If a gate fails, stop and report. Do not start the next phase.

## Phase 1: A small server that works (v0.1.0)

- [x] 1.1 Workspace, root files, `just check`, workflows, and decision records for D1 to D5. Later tasks
  add records for D15 (1.2), D17 (1.3), D22 in task 1.6, and D10 and D11 (2.1); the design's table covers the rest (1.4, 8.1, 8.5)
- [x] 1.2 `mcpref-core`: traits, builder, dispatch, `server/discover`, refusal of older versions, caching hints, pagination, progress, cancellation, logs, and the audit log (2.2, 3.1 to 3.5, 9.1 to 9.4)
- [x] 1.3 `mcpref-tools`, `mcpref-stdio`, `mcpref-server`, `mcpref-example`, `mcpref-custom`, and `mcpref-testkit` (3.2, 3.3, 3.5, 3.8 to 3.11, 4.1, 4.2, 9.3, 10.1, 10.3 to 10.7, 10.9)
- [x] 1.4 Feature switches, `just features`, and `just new` (2.1 to 2.5, 10.2, 10.8)
- [x] 1.5 `scratch` container and `just container` (7.1, 7.2)
- [x] 1.6 `cargo-generate` hook and `just template` (1.1 to 1.4, and 1.5 for the sample tool)

**Gate:** in a project generated with only `tools` and `stdio`, `just new tool` adds a tool, `just check`
passes with no other edit, and that tool answers a call from a `scratch` container.

## Phase 2: The rest of the core, with mounted content (v0.2.0)

- [x] 2.1 `mcpref-content` (5.2, 5.3)
- [x] 2.2 `mcpref-resources`, the option that names the content folder, and the sample content image (1.5, 3.5, 5.1, 5.4 to 5.6)
- [x] 2.3 `mcpref-prompts` and `mcpref-completion` (1.5, 3.5)
- [x] 2.4 `mcpref-input` (3.6, 3.7, 3.10)
- [x] 2.5 `mcpref-subscriptions` (3.5, 10.9)

**Gate:** prompts and resources are served from a mounted OCI image, and each kind of bad content
stops the server with the file named.

## Phase 3: Network and authorization (v0.3.0)

- [x] 3.1 `mcpref-http` with health checks (3.7, 4.1, 4.3 to 4.5, 4.9, 9.5)
- [x] 3.2 `mcpref-conformance` and the conformance check (8.2, 8.3)
- [x] 3.3 `mcpref-auth`: container build first, then metadata, tokens, and scopes (4.5 to 4.7, 7.3)
- [x] 3.4 OAuth Client Credentials and Enterprise-Managed Authorization: settings, callers with no user, tests,
  and guides (4.8, 4.10, 4.11)
- [x] 3.5 `mcpref-telemetry`, with the privacy test run over every signal (9.2, 9.6 to 9.8)

**Gate:** 33 of the 37 required server scenarios pass, and the other four are the known gaps.

## Phase 4: Skills, Tasks, and Apps (v0.4.0)

- [x] 4.1 `mcpref-skills`, from a mounted image (1.5, 5.1 to 5.4, 6.1, 8.4)
- [x] 4.2 `mcpref-tasks`: check `rmcp` for status notifications first (6.1 to 6.3, 6.11, 8.4, 9.3, 10.9)
- [x] 4.3 `mcpref-apps` (6.1)

**Gate:** the suite's Skills and Tasks server scenarios pass (8.4).

## Phase 5: Server Cards and Events (v0.5.0)

- [x] 5.1 `mcpref-server-card`, checked against the published schema (4.4, 6.1, 6.6)
- [x] 5.2 `mcpref-events`: the push test first, then poll and push (6.1, 6.4 except webhooks, 6.9, 10.9)
- [x] 5.3 `mcpref-events-webhook` (6.3 to 6.5, 6.7 to 6.10)

**Gate:** each "MUST" for a server in the Events and Server Cards specifications has a passing test, a
stated reason why it does not apply, or a known gap that the owner accepted.

## Phase 6: Ready to be public (v1.0.0)

- [x] 6.1 Traceability page (8.6)
- [x] 6.2 Tutorial, how-to guides, and reference pages
- [x] 6.3 Ten evaluation questions, from the `mcp-builder` guide, run through a real client

**Gate:** from a fresh clone, one command shows the evidence for every requirement. Making the
repository public and turning Actions on are two separate decisions for the owner.
