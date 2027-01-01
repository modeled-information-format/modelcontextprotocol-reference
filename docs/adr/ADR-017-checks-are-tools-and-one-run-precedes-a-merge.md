---
title: "The checks are tools, and one run of just gate precedes a merge"
description: "The commands just check, just gate, and just release stay as tools. No rule says when to run them, except one run of just gate on the finished work before it merges to main. The Git hooks are removed."
type: adr
category: process
tags:
  - ci
  - process
  - testing
status: accepted
created: 2027-01-01
updated: 2027-01-01
author: project owner
project: modelcontextprotocol-reference
related:
  - ADR-015-three-levels-of-checks.md
  - ADR-005-private-with-local-checks.md
---

# ADR-017: The checks are tools, and one run of just gate precedes a merge

## Status

Accepted. This record supersedes [ADR-015](ADR-015-three-levels-of-checks.md).

## Context

### Background and Problem Statement

[ADR-015](ADR-015-three-levels-of-checks.md) gave the checks three levels, and a rule on when to run each: `just check`
before every commit and after each batch of fixes, `just gate` at the end of a phase and once before a pull request or
a stack is published, and `just release` before a release. Git hooks ran `just check` at each commit and each merge.

The owner found that these timed levels cost more time than the work itself. On 2027-01-01 the owner said that
the sessions ran tests of 20 minutes one after another for no reason, and did not build software.

### Current Limitations

1. **The rules make the checks run too often.** A level runs because a rule names the moment, not because somebody
   needs its answer.
2. **The hooks add a check to every commit and merge.** Nobody chooses that run.
3. **The rule is in many files.** Twelve files of this repository repeated it, and so did each generated project.

## Decision Drivers

### Primary Decision Drivers

1. **Time goes to the work.** NO rule SHALL make a check run more than once on the same finished work.
2. **`main` stays checked.** WHEN work merges to `main`, `just gate` SHALL have passed on it once.

### Secondary Decision Drivers

1. **The commands stay.** THE recipes `check`, `gate`, and `release` SHALL run what they ran before.
2. **One place.** THE rule SHALL be one sentence.

## Considered Options

### Option 1: Keep the timed levels of ADR-015

**Description**: Nothing changes. Each level runs at the moments that ADR-015 names, and the hooks stay.

**Advantages**:

- A fault is found close to the commit that made it.

**Disadvantages**:

- The checks keep the cost that the owner refused.

**Disqualifying Factor**: The owner ordered the rule removed.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: High. The checks take more time than the work.
- **Ecosystem Risk**: Low.

### Option 2: Keep one run before a merge (chosen)

**Description**: The three commands stay as tools. One rule says when to run one: `just gate` runs once on the finished
work, before it merges to `main`. The hooks are removed.

**Advantages**:

- One run for each piece of work.
- `main` still gets only work that passed `just gate`.

**Disadvantages**:

- A fault can sit on a branch until the run before the merge.

**Risk Assessment**:

- **Technical Risk**: Medium. Faults are found later, and several may show at once.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 3: Remove the levels too

**Description**: The recipes `check`, `gate`, and `release` go, with the rules. Each check is run by its own recipe.

**Advantages**:

- Nothing is left that a rule could name.

**Disadvantages**:

- No single command shows that the work is sound.
- The CI workflow, the release workflow, and the generated projects all use the three commands.

**Risk Assessment**:

- **Technical Risk**: High. `main` would have no check that can fail.
- **Schedule Risk**: Medium. The workflows and the template would need new commands.
- **Ecosystem Risk**: Medium. Generated projects would lose commands that their pages name.

## Decision

`just check`, `just gate`, and `just release` stay as tools. Each holds what ADR-015 says it holds, and keeps its time
limit. Anybody may run one at any time.

One rule says when: **run `just gate` once on the finished work, before it merges to `main`. Nothing else is
required.**

The Git hooks are removed: the folder `.githooks`, the recipe `just hooks`, and `scripts/check-hooks.sh`. Nothing runs
at a commit or a merge.

These rules of ADR-015 stay in `AGENTS.md`, because they save time and name no moment: after a failure, do not start
again from the top; run one long level at a time on a computer, and keep the build folder; a check that breaks the
limit of its level is made faster or moves up a level.

[The runbook of a release](../how-to/release.md) still has a step that runs `just release`. That is a step of a
procedure, not a rule for other work.

A generated project gets the same: the three commands, the one rule, and no hooks.

## Consequences

### Positive

1. A piece of work waits for one run of `just gate`, not for a check at each commit and a level at each phase.
2. The rule is one sentence.

### Negative

1. A fault can now reach a branch, stay there through many commits, and be found only at the run before the merge.
2. A commit on a branch may not compile or pass its tests. Nothing checks a single commit.
3. Generated projects lose the hooks too. A project that wants a check at each commit has to add its own.
4. What only `just release` holds is not checked before a merge: every feature alone, the container, the copy, and the
   generated projects. A fault there is found at the release.
5. GitHub Actions is off while the repository is private ([ADR-005](ADR-005-private-with-local-checks.md)). The one
   run before a merge depends on the person or agent who merges.

### Neutral

1. The CI workflow still runs `just gate`, and the release workflow still runs `just release`, when Actions is on.
2. ADR-005 names `just check` before each commit in the description of its chosen option. This record replaces that
   timing. The rest of ADR-005 stands.

## Decision Outcome

Met when these hold:

- No file of the repository or of a generated project says when to run a level, except the one rule.
- The `justfile` has the recipes `check`, `gate`, and `release`, and they run what they ran before.
- The folder `.githooks`, the recipe `hooks`, and `scripts/check-hooks.sh` do not exist.

Mitigations:

- For the first negative consequence, anybody may run `just check` or the tests of what changed, with
  `just test-single NAME`, at any time. No rule requires it.

## Related Decisions

- [ADR-015](ADR-015-three-levels-of-checks.md), which this record supersedes. What each level holds, and its limit,
  come from there.
- [ADR-005](ADR-005-private-with-local-checks.md): the repository is private, and the checks run on the developer's
  computer.

## Links

- [Requirement 8.1](../specs/reference-server/requirements.md#8-quality)
- [Design: Testing](../specs/reference-server/design.md#testing)

## More Information

- **Date:** 2027-01-01
- **Source:** The owner's order of 2027-01-01 to remove, in every place where it exists, the rule
  on when to run `just check`, `just gate`, and `just release`. Asked how far the removal goes, the owner chose:
  "Remove the rules, keep one run before a merge".

## Audit

### 2027-01-01

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| The one rule | `AGENTS.md`, `template/project/AGENTS.md`, `CONTRIBUTING.md` | Gates | Compliant |
| The three commands exist | `justfile` | `check`, `gate`, `release` | Compliant |
| The hooks are gone | `.githooks`, `scripts/check-hooks.sh`, `justfile` | `hooks` | Compliant |

**Summary:** The rule is removed from the pages, and the hooks are deleted. No level was run to show this: the
change is to text and to the hooks only.

**Action Required:** None.
