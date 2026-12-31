---
id: 899656f3-234b-40fc-9a4c-daeb1b3e80f8
type: semantic
created: '2026-12-31T05:55:54Z'
modified: '2026-12-31T22:00:00Z'
namespace: specs/mcp-server
title: "Requirements: template crates that a project never edits"
description: "What generation, the check, and the update must do so that a project takes fixes from the template without a merge."
tags:
  - specs
  - mcp
  - template
  - requirements
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-31T05:55:54Z'
  recordedAt: '2026-12-31T05:55:54Z'
relationships:
  - type: relates-to
    target: /specs/immutable-crates/design.md
  - type: relates-to
    target: /specs/immutable-crates/spike.md
---

# Requirements: template crates that a project never edits

A project made from this template holds two kinds of crates. The **template's crates** stay as the template
made them. The **project's crates** hold the owner's code. An update then replaces the first kind and never
touches the second.

[ADR-014](../../adr/ADR-014-template-crates-are-immutable.md) records the decision, and the
[spike report](spike.md) holds the tests behind it. The [design](design.md) says how each requirement is met.

"The program's crate" below is the crate of the project that builds the server program.

## 1. Fixed names

*As a developer, I want the template's crates in my project to be the template's own, so that I can
replace them when the template changes.*

- 1.1 WHEN a project is generated, THE project SHALL hold every crate of the template under the name that it
  has in the template, apart from the crates that requirement 1.3 names and the crate that only the template uses.
- 1.2 WHEN a project is generated, each file of each template crate in it SHALL be byte for byte the template's.
- 1.3 Generation SHALL give the project's name to the program's crate, to the crate for its own tools, and to
  the crate for its own events, and to no other crate.
- 1.4 Generation SHALL NOT format, or change in any other way, a file of a template crate.
- 1.5 IF the project's name is the name of a template crate, or would give one of the project's crates the name
  of a library in the lock file, THEN generation SHALL refuse the name and say why.
- 1.6 THE template repository itself SHALL still build and pass `just check` without being generated.

## 2. The project's own crates

*As a developer, I want my choices and my code in crates of my own, so that no update can overwrite them.*

- 2.1 THE program's crate SHALL hold the name, the namespace, the description, the chosen features, and the
  list of the project's own tools and events to register.
- 2.2 THE server crate SHALL offer a library entry point that takes the name, the namespace, the description,
  the version, and what to register.
- 2.3 NO template crate SHALL depend on a crate of the project.
- 2.4 WHEN a feature is not chosen, THE program SHALL NOT contain that feature's crate.
- 2.5 WHEN a feature is not chosen, generation SHALL still remove its pages, scripts, and sample content.
- 2.6 THE checks of a project SHALL build and test the project's own crates and what those need, and SHALL NOT
  build a template crate that no chosen feature needs.
- 2.7 WHEN a developer runs `just new` for a tool, an event, or a feature, THE script SHALL write only to the
  project's crates, to the workspace `Cargo.toml`, and to the `justfile`.
- 2.8 THE program SHALL show the project's name in its help, in `server/discover`, and in the names of the
  project's own tools. A page SHALL list each place where the template's name stays.
- 2.9 IF the entry point gets a name, a namespace, or a description that generation would refuse, THEN THE
  program SHALL NOT start, and SHALL say which value is wrong.

## 3. Record and check

*As a developer, I want proof that the template's crates are unchanged, so that I know an update is safe.*

- 3.1 WHEN a project is generated, generation SHALL write a record with the template's version, its commit
  where that is known, the answers given, and a digest of each template crate.
- 3.2 WHEN `just check` runs in a project, a check SHALL compute each digest again, and SHALL fail when one
  differs from the record. It SHALL name the crate and each file that differs.
- 3.3 IF the record is missing or cannot be read, THEN THE check SHALL fail and say how to restore it.
- 3.4 IF a template crate that the record names is missing, or a file was added to one, THEN THE check SHALL fail.
- 3.5 THE check SHALL need no network and no tool beyond those that `just check` already needs.
- 3.6 THE check SHALL ignore build output and the files that Git ignores.
- 3.7 A test SHALL change one byte of a template crate in a generated project, and SHALL show that the check
  then fails.

## 4. Update

*As a developer, I want to take a newer version of the template's crates, so that my server gets its fixes.*

- 4.1 WHEN a developer runs the update with a newer copy of the template, THE script SHALL replace each template
  crate with the newer one and write a new record.
- 4.2 THE script SHALL NOT write to a crate of the project, to its content, or to its pages.
- 4.3 IF a template crate in the project differs from the record before the update, THEN THE script SHALL stop
  before it changes anything, and SHALL name the files.
- 4.4 IF the project has changes that are not committed, THEN THE script SHALL stop before it changes anything.
- 4.5 WHEN the newer template adds or removes a crate, THE script SHALL add or remove its folder and report it.
- 4.6 THE script SHALL report what it did not do: the changes that the workspace `Cargo.toml` needs, and each
  breaking change that the template's changelog names between the two versions.
- 4.7 WHEN the developer asks for a dry run, THE script SHALL show what would change and SHALL change nothing.
- 4.8 IF the newer copy has the version of the record, or an older one, THEN THE script SHALL say so and change
  nothing.
- 4.9 IF the newer copy is not a copy of this template, THEN THE script SHALL stop and say what it expected.
- 4.10 EACH project SHALL hold a skill that leads an agent through an update: run the script, merge the
  workspace `Cargo.toml`, repair the project's crates, and run `just check`.
- 4.11 THE skill SHALL do the work on a branch, and SHALL NOT merge it without the owner's yes.
- 4.12 IF `just check` fails after an update, THEN THE skill SHALL report the failure with its output and leave
  the branch as it is.

## 5. Documents

*As a developer, I want the pages to describe the new layout, so that I know which crates are mine.*

- 5.1 THE pages on how the server is built, on creating a project, and on adding a feature SHALL describe the
  two kinds of crates.
- 5.2 A how-to page SHALL show how to take an update from the template.
- 5.3 THE changelog SHALL name the change, and SHALL mark the new library entry point of the server crate as an
  interface that projects depend on.
- 5.4 THE README of the template SHALL no longer say that a project receives no later fixes.

## Out of scope

- Publishing the template's crates to a registry. ADR-014 keeps it as a later step.
- Moving a project that already exists to the new layout. The design gives the reason under "Settled questions".
- Updating a project's pages, scripts, and workflows from a newer template.
