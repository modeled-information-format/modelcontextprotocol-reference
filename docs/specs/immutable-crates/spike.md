---
id: 52543065-fc49-46de-b037-47f91d5c3abd
type: semantic
created: '2026-12-31T05:26:30Z'
modified: '2026-12-31T05:26:30Z'
namespace: specs/mcp-server
title: "Spike report: template crates that a project never edits"
description: "What generation changes in each crate today, what stops a crate from staying as the template made it, and which form of immutable crates to choose."
tags:
  - specs
  - mcp
  - template
  - spike
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-31T05:26:30Z'
  recordedAt: '2026-12-31T05:26:30Z'
relationships:
  - type: relates-to
    target: /adr/ADR-004-cargo-generate.md
---

# Spike report: template crates that a project never edits

This report tests the task list "make the template's crates immutable" against the repository, and recommends
how to go on. The owner decides. No code in this repository changed.

## Problem and context

A project made from this template cannot take later fixes
([ADR-004](../../adr/ADR-004-cargo-generate.md)). Generation renames every crate and edits some of them, so no
crate in a project is the same as the template's, and an update means a merge by hand.

The goal is a project that holds only its own code. An update to a template crate is then a folder that is
replaced, or a version number that is raised.

### Decision drivers

1. **Updates without a merge.** A template crate in a project is byte for byte the template's, and a check proves it.
2. **Only what was chosen.** ADR-004 says that a crate that was not chosen has to be gone, not only switched off.
3. **The project has its own name.** In the program, the tools, the metrics, and the logs.
4. **No new service to run.** The repository is private, and has no registry.
5. **The owner's code is safe.** An update never overwrites it.

## What the test showed

The tests ran `cargo generate` 0.26.1 on a copy of the files that Git knows, and compared each file of each
generated crate with the template's.

### What generation changes today

| # | Question | Result | Evidence |
|---|---|---|---|
| 1 | How many crates stay identical today? | None | With the name `weather` and the default features, every one of the 10 crates has changed files |
| 2 | Is the rename the only cause outside the server crate? | Yes | With the name `mcpref`, so that nothing is renamed, 9 of 10 crates are byte for byte the template's |
| 3 | Does that hold for other choices of features? | Yes | Without a rename, every crate but `mcpref-server` is identical: 2 of 3, 6 of 7, 13 of 14, and 23 of 24 crates, for four sets of features up to all of them |
| 4 | Does the rename only replace the name? | No | After the rename, `cargo fmt` puts `use` lines in another order. In `mcpref-core`, 8 files differ by more than the name |
| 5 | Where are the marks `only:` and `end:`? | Only in `mcpref-server` | 20 opening marks in 10 files: `Cargo.toml`, `src/features.rs`, three files in `src/features/`, and five tests |
| 6 | What else changes in `mcpref-server`? | Four things | The list of features and the tests in `Cargo.toml`, the entries in `src/features.rs`, the files in `src/features/` and `tests/` of features that were not chosen, and the namespace and description in `src/about.rs` |

### What stands in the way

| # | Question | Result | Evidence |
|---|---|---|---|
| 7 | Can a crate that was not chosen be removed while `mcpref-server` stays unedited? | **No**, with copied source | With the folder `crates/mcpref-telemetry` removed, Cargo stops: `failed to load manifest for dependency mcpref-telemetry`. Cargo reads every path dependency, also an optional one that is off |
| 8 | Can a crate of the project choose the features, with no template crate edited? | Yes | A crate `weather` with `mcpref-server = { default-features = false, features = ["stdio", "tools"] }` and a `main.rs` of ten lines built and ran. Only `core`, `custom`, `server`, `stdio`, and `tools` were compiled in, and no template crate changed |
| 9 | Do the project's own crates depend on the server, or the other way? | The wrong way | `mcpref-server` depends on `mcpref-custom` and `mcpref-custom-events`, which hold the project's code, and names them in `src/features.rs` |
| 10 | Does the name of the project sit inside template crates? | Yes | The metrics `mcpref_requests` and four more in `mcpref-telemetry`, the tracer name there, the log target `mcpref::event` in `mcpref-core`, and the name in `src/about.rs` |
| 11 | Do the samples carry the name? | Yes | The tools `mcpref_save_note` and `mcpref_list_notes` in `mcpref-example`, which tests in `mcpref-server` use 16 times |
| 12 | Does anything else write into a template crate? | Yes | `just new feature` adds a crate and edits `mcpref-server`. `scripts/check-template.sh` fails a project that still holds the word `mcpref` |
| 13 | How many pages hold the name `mcpref`? | 18 | 15 pages in `docs/how-to`, 2 in `docs/reference`, and 1 in `docs/explanation` |

### What the task list had right, and what it missed

- **Right:** `template/hook.rhai`, `template/setup.mjs`, `scripts/check-template.sh`, and
  `crates/mcpref-server/src/features.rs` exist, and do what the list assumes.
- **Right:** the server already has a library, `mcpref_server::command` and `mcpref_server::run`. It takes no
  name, description, or list of features yet.
- **Missed:** row 7. With copied source, "immutable" and "only what was chosen" cannot both hold for the server crate.
- **Missed:** row 9. The dependency between the server and the custom crates has to turn round.
- **Missed:** rows 10 to 12.

### What was not tested

- A real update: no script replaced a crate in a project and ran its checks.
- A registry, private or public, and how `cargo publish` treats 24 crates with one version.
- How a project that already exists moves to the new layout.
- Whether `cargo-generate` can leave out folders without the script. Today the script removes them.

## Options considered

### Option A: fixed names, copied source, every crate present

A project gets every template crate, unedited, in a folder such as `crates/template/`. A crate of the project
chooses the features, as in row 8. A crate that was not chosen is on disk but is never compiled.

### Option B: fixed names, copied source, and a generated server crate

As Option A, but crates that were not chosen are removed. The server's `Cargo.toml` and `src/features.rs`
are then written at generation, so `mcpref-server` is not immutable. The check treats it as a file made from
a recorded recipe: it generates the file again and compares.

### Option C: crates published to a registry

A project has no template source at all. Its own crate names `mcpref-server` with a version and a list of
features, and Cargo downloads only the crates that those features need.

### Option D: change nothing

Projects stay as they are, and take fixes by hand from the changelog.

## Trade-offs

| Driver | A: every crate present | B: generated server crate | C: registry | D: no change |
|---|---|---|---|---|
| 1. Updates without a merge | Yes. Replace one folder | Yes for all but one crate. The server is generated again | Yes. Raise a version | No |
| 2. Only what was chosen | No. Not compiled, but on disk (rows 7 and 8) | Yes | Yes. Never downloaded | Yes |
| 3. Own name | Needs rows 10 and 11 solved | The same | The same | Yes, today |
| 4. No new service | Yes | Yes | No. Needs a registry, and the repository is private | Yes |
| 5. Owner's code is safe | Yes, once row 9 is turned round | The same | The same | Yes |
| Work | Smallest: rows 9 to 13 | A and a recipe for the server crate | A and publishing, versions, and a release process for 24 crates | None |

## Decision

**Recommended: Option A now, built so that Option C is a later step and not a second design.**

The table gives the reasons. Rows 2 and 3 show that 23 of 24 crates need nothing but an end to the rename. Row 8
shows that a crate of the project can choose the features with no template crate edited. Option A needs only
that, and the work of rows 9 to 13, which every option needs.

Option A gives up driver 2 in one sense: source that was not chosen stays on disk. It is not compiled, so it is
not in the program or the container. The decision record has to change that driver of ADR-004 from "gone" to
"not built". If the owner will not accept that, Option B keeps the driver at the cost of one generated crate.

Option C is where this leads. Once a project's crate names the server with features, changing a path to a
version is one line.

This recommendation is not yet a decision. The owner's answer goes into the decision record of phase 1.

## Implementation notes

These change the task list.

- **Phase 2, fixed names.** Stop the rename of crates in `template/setup.mjs`. Keep it for the program, the
  pages, and the project's own crates. Drop `cargo fmt` from the template crates, which row 4 shows is what
  changes them further. Change the check in `scripts/check-template.sh` that refuses the word `mcpref`.
- **Phase 3, turn the dependency round (row 9).** The project's crate depends on the server, and hands it the
  tools and events to register. `mcpref-server` no longer names `mcpref-custom` or `mcpref-custom-events`.
- **Phase 3, the name goes in at run time (row 10).** `run` takes the namespace, the name, and the description.
  The metrics, the tracer, and the log target take their prefix from it, or keep one fixed prefix that the
  decision record names.
- **Phase 3, the samples (row 11).** Decide whether `mcpref-example` is a template crate with fixed tool names,
  or a part of the project that the owner may edit.
- **Phase 3, the marks (row 5).** With Option A no mark is removed from a crate, so the marks in
  `mcpref-server` can stay. The marks in pages and scripts work as today.
- **Phase 3, `just new feature` (row 12).** It adds a crate of the project and registers it in the project's
  crate, not in `mcpref-server`.
- **Phase 4, the check.** Record a digest of each template crate's folder with the template's commit. The check
  computes the digests again. Write the test that edits one byte of a template crate, and watch it fail first.
- **Phase 6, the pages (row 13).** 18 pages hold the name. Where it names a crate, the page needs no rename with fixed names, and is the same
  in every project.

## Consequences

**Easier:** a fix in a template crate reaches a project as a replaced folder. A project's own code is in
two or three crates that no update touches. The pages are the same in every project.

**Harder:**

- With Option A, a project holds source that it does not use.
- Crate names such as `mcpref-core` appear in every project, so the placeholder needs a real name before the
  first release.
- The server's library becomes an interface that projects depend on, so a change to it is a breaking change.

**To look at again:** a registry, when the repository is public.

## Order with the OCI artifact work

The OCI work adds a crate, edits the workspace `Cargo.toml`, and adds entries to `mcpref-server`. If this
work comes first, the new crate arrives once, in the new layout. If it comes second, the new crate is one more to
move. The first order is less work.

## How to repeat the test

- Copy the files that Git knows to a folder, as `scripts/check-template.sh` does.
- Run `cargo generate --path COPY --name NAME -d features=LIST --allow-commands`, once with a new name and once
  with the name `mcpref`.
- Compare each file under `crates/` of the result with the copy, with `cmp`.
- For row 7, remove `crates/mcpref-telemetry` and its line in the workspace, and run `cargo metadata`.
- For row 8, add a crate with the dependency shown there and a `main.rs` that calls `mcpref_server::command`
  and `mcpref_server::run`, and build it.
