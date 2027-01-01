---
title: "Three levels of checks, with the longest before a release only"
description: "The checks have three levels, and each holds the one before it: just check before every commit, just gate at the end of a phase, and just release before a release. The container, the copy, and the generated projects run only at the last level."
type: adr
category: process
tags:
  - ci
  - process
  - testing
status: superseded
created: 2026-12-31
updated: 2027-01-01
author: project owner
project: modelcontextprotocol-reference
related:
  - ADR-005-private-with-local-checks.md
  - ADR-004-cargo-generate.md
  - ADR-017-checks-are-tools-and-one-run-precedes-a-merge.md
---

# ADR-015: Three levels of checks, with the longest before a release only

## Status

Superseded on 2027-01-01 by [ADR-017](ADR-017-checks-are-tools-and-one-run-precedes-a-merge.md). The three commands
stay. The rules on when to run them, and the Git hooks, are gone.

Before that: proposed. The owner chose Option 3 on 2026-12-31, and had not accepted this text.

## Context

### Background and Problem Statement

[ADR-005](ADR-005-private-with-local-checks.md) makes the checks on the developer's computer the only ones while the repository is private. It names two commands: `just check` before each commit, and `just gate` at the end of each phase.

Both grew. `just check` came to hold coverage, the minimum Rust version, the licence check, the documentation build, and the conformance suite. `just gate` added every feature set, the container for two processors, a copy that repeats `check` and the feature sets, and five generated projects that each run their own `check`.

One full `just gate` took one to two hours. Its log held 45 Cargo builds that added up to 184 minutes of build time. The tests themselves ran for 7 minutes. Most of the builds were in the copy and in the generated projects.

### Current Limitations

1. **The long checks run too often.** Each phase, and each repeat within a phase, pays for the copy and the five projects.
2. **A late fault repeats everything.** Three runs failed at the last step on a fault of one line. Each was run again from the start.
3. **Nothing shows where the time goes.** No step printed how long it took.
4. **The commit check is not light.** It builds the workspace four times: for the lints, for coverage, for the minimum Rust version, and for the documentation.

## Decision Drivers

### Primary Decision Drivers

1. **Progressive.** EACH level SHALL hold the level before it, SHALL take longer, and SHALL run less often.
2. **A light commit check.** `just check` SHALL build the workspace for the lints and for the tests, and for nothing else.
3. **Nothing is dropped.** EVERY check that ran before SHALL still run at some level.
4. **A failure does not repeat everything.** WHEN a step fails, THE rules SHALL say which steps to run again.

### Secondary Decision Drivers

1. **Time is visible.** `just gate` and `just release` SHALL print how long each step took.
2. **No new tool.** THE change SHALL need no package beyond those that the checks already use.

## Considered Options

### Option 1: Keep two levels, and make them faster

**Description**: `check` and `gate` keep their content. The work goes into build caches, shared build folders, and fewer repeated builds.

**Advantages**:

- No rule or page changes.
- A broken template is still found at the end of each phase.

**Disadvantages**:

- The copy and the five projects still run at each phase. They are where the time goes.
- The commit check stays heavy.

**Disqualifying Factor**: It does not make the long checks run less often, which is what the owner asked for.

**Risk Assessment**:

- **Technical Risk**: Medium. A shared build folder makes a coverage report count programs that are not the project's.
- **Schedule Risk**: Medium. The gain is not known before the work is done.
- **Ecosystem Risk**: Medium. A build cache would be a new tool.

### Option 2: Three levels, with one generated project in the phase level

**Description**: As Option 3, but `gate` also generates the smallest project and runs its checks.

**Advantages**:

- A fault in generation is found at the end of the phase.

**Disadvantages**:

- The phase level gains several builds and a second tool, `cargo-generate`.
- One project of five gives a false sense of cover: the faults so far were in the larger ones.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Medium. The phase level grows again.
- **Ecosystem Risk**: Low.

### Option 3: Three levels, with the long checks at release (chosen)

**Description**: `check`, `gate`, and `release`, as the owner's standard has them. The container, the copy, and the generated projects run only in `release`. A written rule says what to run again after a failure. No script remembers which steps passed.

**Advantages**:

- The commit check holds only what a commit needs.
- The longest checks run least often, on code that already passed the two levels before.
- The same levels, names, and limits as in the owner's other projects.

**Disadvantages**:

- A broken template or container is found later, at the release level.
- The rule for what to run again depends on the judgment of the person or agent who follows it.

**Risk Assessment**:

- **Technical Risk**: Medium. A fault in generation can sit unseen for a whole phase.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

The checks have three levels. Each holds the one before it. The levels, their names, and their limits come from the testing skill of the owner's standard, project-standards 0.12.0.

| Level | When | Holds | Limit |
|---|---|---|---|
| `just check` | Before every commit, and after each batch of fixes | The format check, the lints, the tests without the examples in the documentation, the form of the pages, and the form of the scripts and workflows | 2 minutes |
| `just gate` | At the end of a phase, once before a pull request or a stack is published, and in CI on every pull request | `check`, then coverage that fails below 90% of the lines, the minimum Rust version, the licence check, the examples in the documentation, the documentation build, the conformance suite, and two feature sets: no feature, and all of them | 15 minutes |
| `just release` | Before a release, and at no other time | `gate`, then every feature alone, the container for two processors, the copy that `just check-new` makes, the five generated projects, and the list that shows each requirement is met | None |

A generated project gets the same three levels, without the conformance suite, the copy, the generated projects, and the list.

`just gate` and `just release` print how long each step took, because `just` can: the `justfile` sets `JUST_TIME` for the commands that its recipes start. There is no timing script.

A written rule in `AGENTS.md` says what to run after a failure. No script remembers which steps passed:

1. **Do not start again from the top.** Correct the fault. Then run the failed step, every step whose input the correction touched, and the steps that had not run yet.
2. **If you cannot tell what a step reads, run it.**
3. **Report which steps ran on which commit.**
4. **`release` is the exception.** It needs one complete run on the commit to be released. That run belongs to the pull request of the release: whoever creates that pull request runs `just release` and puts the result in it.

`AGENTS.md` has three more rules. Never run `gate` or `release` inside a loop of fixes. Run one long level at a time on a computer. Keep the build folder between runs.

A check that breaks the limit of its level is made faster or moves up a level.

The Git hooks run `just check` at each commit and merge, and nothing runs at a push. The CI workflow runs `just gate`, and the release workflow runs `just release`.

The steps of a level run one after another, in a fixed order. Only the parts of `check` that do not share a build folder run at the same time, as before.

## Consequences

### Positive

1. A commit waits for two builds of the workspace, not four.
2. The copy and the five projects are built once for each release, not once for each phase.
3. Each run shows which step took the time.
4. After a failure, only the steps that the fault could touch run again, and those that had not run yet.

### Negative

1. A broken template or container is found later, at the release level. The phase that broke it may be closed by then.
2. Coverage under 90% is found at the end of a phase, not at the commit.
3. A mistake in a workflow's use of Docker or `cargo-generate` shows only in the release workflow.
4. The rule for what to run again relies on judgment. A step that is wrongly left out is found at the next complete run, which is `release` at the latest.
5. In `release`, the generated projects run their tests once, under coverage. Only one of the five runs the three levels as a developer would.

### Neutral

1. The tests run twice in `gate`: once in `check`, and once under coverage.
2. The steps of `gate` take turns. Coverage and the minimum Rust version used to build at the same time.

## Decision Outcome

Met when these hold:

- `just check` runs no coverage, no build on the minimum Rust version, no licence check, no documentation build, and no conformance suite.
- `just release` passes, and prints the time of each step.
- `AGENTS.md` holds the rule for what to run after a failure.

Mitigations:

- For the first negative consequence, `just release` can be run at any time. Run it after a change to `template/`, to `scripts/check-template.sh`, to the `Dockerfile`, or to `scripts/container.sh`, and do not wait for the release.

## Related Decisions

- [ADR-005](ADR-005-private-with-local-checks.md), which names the two commands that this record splits into three. Its decision stands: the repository is private, and the checks run on the developer's computer.
- [ADR-004](ADR-004-cargo-generate.md), whose generated projects are now checked at the release level.

## Links

- [Requirement 8.1](../specs/reference-server/requirements.md#8-quality)
- [Design: Testing](../specs/reference-server/design.md#testing)

## More Information

- **Date:** 2026-12-31
- **Source of the levels:** project-standards 0.12.0, the testing skill, "Three levels".
- **Source:** The owner's words of 2026-12-31: "the gates must be progressive the final checks aka the release get the most attention and take the longest", and that they run the fewest, only after highly proven code. The owner then chose three levels with the long checks at release, and a written rule for what to run again after a failure, not a script that remembers passed steps.
- **Measured before:** one `just gate` held 45 Cargo builds with 184 minutes of build time in all, and 7 minutes of tests.

## Audit

### 2026-12-31

**Status:** Pending

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| The three levels exist | `justfile` | `check`, `gate`, `release` | Not assessed |

**Summary:** The record is proposed. The owner has not accepted it.

**Action Required:** Assess when the owner accepts the record.

### 2027-01-01

**Status:** Non-Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| The three levels exist, and hold what this record says | `justfile` | `check`, `gate`, `release` | Compliant |
| The rules on when to run a level, and the Git hooks | `AGENTS.md` | Gates | Non-Compliant: removed by ADR-017 |

**Summary:** [ADR-017](ADR-017-checks-are-tools-and-one-run-precedes-a-merge.md) supersedes this record.

**Action Required:** None. Follow ADR-017.
