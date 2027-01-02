---
title: "A project never edits the template's crates"
description: "The template's crates keep fixed names and stay byte for byte as the template made them. The owner's code lives only in the project's own crates. This amends ADR-004."
type: adr
category: architecture
tags:
  - template
  - tooling
  - updates
status: superseded
created: 2026-12-31
updated: 2027-01-02
author: project owner
project: modelcontextprotocol-reference
related:
  - ADR-004-cargo-generate.md
  - ADR-008-script-sets-up-a-project.md
  - ADR-018-generated-projects-use-published-crates.md
---

# ADR-014: A project never edits the template's crates

## Status

Superseded by [ADR-018](ADR-018-generated-projects-use-published-crates.md) on 2027-01-02, once the 23 reusable `mcpref-*` crates were published to crates.io. Previously accepted on 2026-12-31 (Option 1).

## Context

### Background and Problem Statement

A project made from this template cannot take later fixes. [ADR-004](ADR-004-cargo-generate.md) accepted that as a cost.

The [spike report](../specs/immutable-crates/spike.md) measured why. Generation renames every crate, formats the result, and edits the server crate. So no crate in a project is the same as the template's, and an update is a merge by hand.

The report also showed how little stands in the way. Without the rename, 23 of 24 crates are already byte for byte the template's. Only `mcpref-server` changes, because it holds the owner's choices.

### Current Limitations

1. **No path for fixes.** A security fix in `mcpref-core` reaches a project only when a person copies it.
2. **The owner's choices sit in a template crate.** The name, the namespace, the description, and the list of features are in `mcpref-server`.
3. **The dependency points the wrong way.** `mcpref-server` depends on `mcpref-custom` and `mcpref-custom-events`, which hold the project's code.

## Decision Drivers

### Primary Decision Drivers

1. **Updates without a merge.** WHEN a template crate in a project is replaced by a newer copy, THE project SHALL need no merge inside that crate.
2. **Proof.** THE project's `just check` SHALL fail when a template crate differs from the copy that was recorded.
3. **The owner's code is safe.** AN update SHALL NOT write to a crate of the project.
4. **No new service.** THE work SHALL NOT need a registry, because the repository is private.

### Secondary Decision Drivers

1. **Only what was chosen.** ADR-004 says that a crate that was not chosen has to be gone. This record weakens that driver, and says so.
2. **The project has its own name**, in the program, the tools, and the metrics.

## Considered Options

### Option 1: Fixed names, copied source, every crate present (chosen)

**Description**: A project gets every template crate, unedited, under its template name. A crate of the project chooses the features and holds the owner's code. A crate that was not chosen is on disk and is not built.

**Advantages**:

- An update replaces folders.
- It needs the least work: an end to the rename, and the changes that every option needs.
- A later move to a registry changes a path to a version, in one file.

**Disadvantages**:

- A project holds source that it does not use.
- The lock file names the dependencies of every template crate, also of those that are not built.

**Risk Assessment**:

- **Technical Risk**: Medium. Cargo makes every path dependency in the folder a member of the workspace. The project has to build only its own crates, and no test in the spike covered that.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 2: Fixed names, copied source, and a generated server crate

**Description**: As Option 1, but crates that were not chosen are removed. Generation then writes the server's `Cargo.toml` and `src/features.rs`.

**Advantages**:

- A project holds only what was chosen.

**Disadvantages**:

- `mcpref-server` is not immutable. The check has to generate it again from a recipe, and compare.

**Disqualifying Factor**: The owner preferred one rule with no exception.

**Risk Assessment**:

- **Technical Risk**: Medium. The recipe is a second generator to keep right.
- **Schedule Risk**: Medium.
- **Ecosystem Risk**: Low.

### Option 3: Crates published to a registry

**Description**: A project has no template source. Its own crate names `mcpref-server` with a version and a list of features.

**Advantages**:

- An update raises a version.
- Cargo downloads only what the features need.

**Disadvantages**:

- It needs a registry, a version policy, and a release process for 24 crates.

**Disqualifying Factor**: The repository is private and has no registry. It stays a later step.

**Risk Assessment**:

- **Technical Risk**: Medium.
- **Schedule Risk**: High.
- **Ecosystem Risk**: Medium. The placeholder name `mcpref` would become a public name.

### Option 4: Change nothing

**Description**: Projects take fixes by hand from the changelog.

**Advantages**:

- No work.

**Disadvantages**:

- Every limitation above stays.

**Disqualifying Factor**: It does not meet the first primary driver.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

The template's crates are immutable in a project.

1. **Fixed names.** Generation no longer renames a template crate. `mcpref-core` is `mcpref-core` in every project.
2. **Three crates belong to the project** and take its name: the program, `NAME-custom`, and `NAME-custom-events`. The owner's code lives only there.
3. **The program's crate holds the owner's choices**: the name, the namespace, the description, the features, and the list of what to register. It depends on `mcpref-server` and calls its library.
4. **The dependency turns round.** `mcpref-server` no longer names `mcpref-custom` or `mcpref-custom-events`.
5. **Every template crate is present.** A crate that was not chosen is not built, and so is not in the program or the container.
6. **A record and a check.** Generation writes a file with the template's version and a digest of each template crate. `just check` fails when a digest differs.
7. **An update replaces folders.** A script does it, and a skill in each project leads an agent through the rest.

This amends two statements of ADR-004:

| ADR-004 says | From now on |
|---|---|
| "Crates that were not chosen have to be gone, not only switched off" | A template crate that was not chosen is present and not built. Pages, scripts, and content that were not chosen are still removed |
| "A project does not receive later fixes" | A project takes them by replacing its template crates |

`cargo generate` still creates projects, and the hook script still sets them up, as ADR-004 and [ADR-008](ADR-008-script-sets-up-a-project.md) say.

## Consequences

### Positive

1. A fix in a template crate reaches a project as a replaced folder.
2. An update cannot overwrite the owner's code, because that code is in other crates.
3. The pages that name a crate are the same in every project.

### Negative

1. A project holds source that it does not use, and its lock file names dependencies that it does not build.
2. The name `mcpref` appears in every project, so the placeholder needs a real name before the first public release.
3. The library of `mcpref-server` becomes an interface that projects depend on. A change to it is a breaking change.
4. A project no longer runs the tests of the template's crates. The template runs them.

### Neutral

1. A registry stays possible. It changes one file in a project.

## Decision Outcome

Met when these hold:

- `scripts/check-template.sh` compares every template crate of a generated project with the template's, and finds no difference.
- The check in a project fails after one byte of a template crate changes.
- A project that was generated from an older commit takes an update, and passes its own `just check`, with no edit by hand inside a template crate.

Mitigations:

- For the first negative consequence, the project builds only its own crates, so unused source costs disk space and nothing else.
- For the third, the changelog marks each change to the library of `mcpref-server` as breaking.

## Related Decisions

- [ADR-004](ADR-004-cargo-generate.md), which this record amends
- [ADR-008](ADR-008-script-sets-up-a-project.md)

## Links

- [Spike report](../specs/immutable-crates/spike.md)

## More Information

- **Date:** 2026-12-31
- **Source:** The owner's answer of 2026-12-31 to the spike report: every crate present, and unchosen ones not built.
- **Open:** whether a project that already exists gets a path to the new layout, and when a registry comes. The design lists both with a recommendation.

## Audit

### 2026-12-31

**Status:** Pending

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| Not built yet | None | None | Not assessed |

**Summary:** Only the spike report and this record exist.

**Action Required:** Check again when the tests named under "Decision Outcome" exist.
