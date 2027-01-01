---
id: ca00aabe-9a07-4822-b6ec-092daf881e69
type: procedural
created: '2026-12-31T05:55:54Z'
modified: '2027-01-01T00:30:00Z'
namespace: specs/mcp-server
title: "Tasks: template crates that a project never edits"
description: "Six phases, each with a gate, from the decision record to the pages."
tags:
  - specs
  - mcp
  - template
  - tasks
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-31T05:55:54Z'
  recordedAt: '2026-12-31T05:55:54Z'
relationships:
  - type: relates-to
    target: /specs/immutable-crates/design.md
  - type: relates-to
    target: /specs/immutable-crates/requirements.md
---

# Tasks: template crates that a project never edits

The work is one stack of pull requests. Each numbered item is one pull request, lowest first, and holds its own
tests and pages. Numbers in parentheses are [requirements](requirements.md). The [design](design.md) says how
each is met, and each task also settles the questions that "Settled when built" there gives it.

A task is ticked when its work is on `main`.

Every phase ends with the same gate:

1. `just gate` passes on the top of the stack.
2. The owner looks at the result and says whether the next phase starts.

If a gate fails, stop and report. Do not start the next phase.

**A safety rule needs a test that fails without it.** Each task below that has one names it under "Fails
first". Write that test before the rule, and watch it fail.

## Phase 1: Decide

- [x] 1.1 The owner accepts ADR-014, or changes it. Its status becomes "accepted". No code changes before this.

## Phase 2: Fixed names

- [x] 2.1 `template/setup.mjs` no longer renames a template crate, edits one, or formats one. It removes only
  `mcpref-conformance`, which only the template uses, and a custom crate whose feature was not chosen. It
  still renames the program and the two custom crates. `template/hook.rhai` needs no change. (1.1, 1.3, 1.4)
- [x] 2.2 `checkAnswers` refuses a project name that starts with `mcpref`. (1.5)
  - Fails first: a line in `scripts/check-template.sh` that expects the refusal of the name `mcpref-core`.
- [x] 2.3 `scripts/check-template.sh` allows the crate names, expects every template crate to be present, and
  compares each of their files with the template's. (1.1, 1.2)
  - Fails first: the comparison, run before task 2.1 is merged into the branch. It has to name `mcpref-server`.
- [x] 2.4 The `justfile` of a project builds, lints, tests, and measures only the project's crates and the
  template crates that a chosen feature needs. Show with `cargo tree`, the build log, and Cargo's list of the
  crates that the lint uses that the smallest project compiles no crate that was not chosen. The log names
  crates only on a first run, and the list on every run. (2.4, 2.6, 1.6)
  - Fails first: the same proof with `--workspace`, which has to show a crate that was not chosen.
  - If `-p` cannot do this, stop and report. ADR-014 names the way back.

Until task 3.3, the server crate still differed in a project. Task 2.3 listed it as the one known exception,
and task 3.3 removed the exception.

## Phase 3: Move the owner's choices out of the server crate

- [x] 3.1 `mcpref-server` gets the type `App`, with `new`, `tools`, `events`, `command`, `run`, and `main`.
  `src/about.rs` goes. `App` refuses a value that generation would refuse, when it runs. (2.2, 2.9)
  - Fails first: a test in `mcpref-server` that starts an `App` with the namespace `not a domain`.
- [x] 3.2 A new crate, `crates/mcpref`, is the program. It holds the name, the namespace, the description, the
  version, the features, and the registration. `mcpref-server` no longer depends on `mcpref-custom` or
  `mcpref-custom-events`. (2.1, 2.3)
  - Fails first: a line in `scripts/check-template.sh` that reads `cargo metadata`, and fails when a template
    crate depends on a crate of the project.
- [x] 3.3 `template/setup.mjs` writes the answers and the chosen features into the program's crate, and no
  longer edits `mcpref-server`. The marks `only:` and `end:` in `mcpref-server` stay as they are. The exception
  of task 2.3 goes. (1.2, 2.1, 2.5)
- [x] 3.4 The name reaches the help, `server/discover`, the metrics, and the tracer from `App`. A page lists
  where the name `mcpref` stays. (2.8)
- [x] 3.5 The safety test for the project's own tools moves to the program's crate. (2.6)
  - Fails first: generate a project, add a tool that breaks a rule of the safety kit, and see the project's
    safety test fail. The first wording asked for a tool that writes and has no audit target. The types of
    `mcpref-tools` do not let anyone write such a tool.
- [x] 3.6 `scripts/new.mjs` adds a feature as a crate of the project and registers it in the program's crate.
  `scripts/check-new.sh` covers it. (2.7)
  - Fails first: after `just new feature`, the comparison of task 2.3 on the server crate.

## Phase 4: Record and check

- [x] 4.1 `template/setup.mjs` writes `template.toml` with the version, the commit where it is known, the
  answers, and the digests. (3.1)
- [x] 4.2 `scripts/check-template-crates.mjs` computes the digests again, and the project's `just check` runs
  it. (3.2 to 3.6)
  - Fails first, each as a case in `scripts/check-template.sh`, written before the script exists:
    one byte changed in `crates/mcpref-core/src/lib.rs` (3.7), a file added to a template crate (3.4), a
    template crate removed (3.4), and the record removed (3.3). The case for one byte runs the step of
    `just check` that holds the script, and the other cases run the script.

## Phase 5: Update procedure

- [x] 5.1 `scripts/update-template.mjs` replaces the template crates from a newer copy, writes the record, and
  reports what is left to do. It has a dry run. (4.1, 4.5 to 4.9)
  - Fails first: `scripts/check-template.sh` generates a project, updates it from a copy of the template with a
    higher version and changed crates, and runs its `just check`. The first wording asked for a project from an
    older commit. No commit before this work gives a project a record, and every commit so far has one
    version, which the update refuses by requirement 4.8.
- [x] 5.2 The script stops before any change when a template crate was edited, and when the work tree is not
  clean. It writes nowhere but the template crates and the record. (4.2 to 4.4)
  - Fails first, three cases: an edited template crate, a file that is not committed, and a comparison of
    every other file before and after an update.
- [x] 5.3 The skill `template/project/.claude/skills/update-template/SKILL.md`. It works on a branch, reports
  the real result of `just check`, and never merges. (4.10 to 4.12)

## Phase 6: Documents

- [ ] 6.1 `docs/explanation/how-the-server-is-built.md`, `docs/how-to/create-a-project.md`, and
  `docs/how-to/add-a-feature.md` describe the two kinds of crates. (5.1)
- [ ] 6.2 A new page, `docs/how-to/update-from-the-template.md`: "Take an update from the template". It also
  says what the owner of an older project can do. (5.2)
- [ ] 6.3 `CHANGELOG.md` and `README.md`. The requirements, the design, and ADR-004 of the reference server get
  a note that ADR-014 amends them. (5.3, 5.4)

## What each phase costs

Each pull request runs the full check once. Phases 2 to 5 also run `scripts/check-template.sh`, which generates
five projects and more, and is the slowest check in the repository.
