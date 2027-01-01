---
id: c09f56a5-f125-459a-929a-e02db9b4f37e
type: semantic
created: '2026-12-31T05:55:54Z'
modified: '2027-01-01T00:30:00Z'
namespace: specs/mcp-server
title: "Design: template crates that a project never edits"
description: "How generation, the program's crate, the record, the check, and the update are built, with what was checked in the source and what was not."
tags:
  - specs
  - mcp
  - template
  - design
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-31T05:55:54Z'
  recordedAt: '2026-12-31T05:55:54Z'
relationships:
  - type: relates-to
    target: /specs/immutable-crates/requirements.md
  - type: relates-to
    target: /specs/immutable-crates/spike.md
  - type: relates-to
    target: /specs/immutable-crates/tasks.md
---

# Design: template crates that a project never edits

The requirements are in [`requirements.md`](requirements.md). Numbers in parentheses refer to them. The
[tasks](tasks.md) give the order of the work.

Each statement about the code was checked in the source on the branch of this page, unless it says "not
tested". Row numbers refer to the tables of the [spike report](spike.md).

## Approach

Generation stops renaming the template's crates. A new crate, the program's crate, takes over everything that
the owner chooses. It depends on `mcpref-server` and calls its library. The two crates for the owner's tools
and events hang below the program's crate and no longer below the server.

After that, a template crate has no reason to change in a project. A record of digests proves that it has not,
and an update replaces the folders.

## What a project looks like

For a project named `weather`:

```text
weather/
├── Cargo.toml                    the workspace: the project merges it by hand in an update
├── template.toml                 the record: version, answers, and a digest of each template crate
├── crates/
│   ├── weather/                  the program's crate: name, features, registration        (project)
│   ├── weather-custom/           the project's own tools                                  (project)
│   ├── weather-custom-events/    the project's own events                                 (project)
│   ├── mcpref-core/              unchanged                                                (template)
│   ├── mcpref-server/            unchanged                                                (template)
│   └── mcpref-…/                 every other template crate, chosen or not                (template)
└── scripts/
    ├── check-template-crates.mjs the check
    └── update-template.mjs       the update
```

- Template crates stay in `crates/`, where the template has them. A folder of their own, such as
  `crates/template/`, would change every path in the template for no gain. (1.1)
- `mcpref-conformance` stays a crate that only the template has, and generation removes it as today. (1.1)

## What generation does

`template/hook.rhai` passes the answers on as today. It needs no change. `template/setup.mjs` changes as this
table shows.

| Step in `setup.mjs` today | From now on | Requirement |
|---|---|---|
| `rename` replaces `mcpref` in every file | It skips the folders of template crates. It still runs on the project's three crates, the pages, the scripts, and the root files | 1.2, 1.3 |
| `renameSync` renames every folder in `crates` | It renames only `mcpref`, `mcpref-custom`, and `mcpref-custom-events` | 1.3 |
| `removeFeatures` removes the crates that were not chosen, and edits the server's `Cargo.toml` and `src/features.rs` | It removes no template crate and edits none. It writes the chosen features into the program's `Cargo.toml` | 1.2, 2.1, 2.4 |
| `dropMarked` removes lines between `only:` and `end:` in every file | It skips template crates. The marks in pages, scripts, and root files work as today | 1.4, 2.5 |
| The edit of `src/about.rs` in the server | The same values go into the program's crate | 2.1 |
| `cargo fmt --all` | `cargo fmt` for the project's three crates only | 1.4 |
| `checkAnswers` refuses a name that a library in the lock file has | It also refuses a name that starts with `mcpref` | 1.5 |
| Nothing | It writes `template.toml` last | 3.1 |

The pages and scripts that generation removes for a feature that was not chosen are removed as today. (2.5)

## The program's crate

In the template it is `crates/mcpref`, so that the template builds by itself (1.6). It holds:

- `Cargo.toml`, with the program, a dependency on `mcpref-server` with `default-features = false`, and one
  feature for each feature of the server, which passes it on. Its `default` list is the answer to "Which
  features?". Generation removes the features that were not chosen from this file, because it belongs to the
  project. (2.1, 2.4)
- `src/main.rs`, which is today's `crates/mcpref-server/src/main.rs` with the owner's values added. (2.1)

```rust
fn main() -> ExitCode {
    let app = mcpref_server::App::new("com.example", "weather", "Forecasts for hikers", env!("CARGO_PKG_VERSION"));
    #[cfg(feature = "tools")]
    let app = app.tools(weather_custom::register);
    #[cfg(feature = "events")]
    let app = app.events(weather_custom_events::register);
    app.main()
}
```

The spike built such a crate with ten lines and no template crate edited (row 8).

### As built in tasks 3.2 and 3.3

The crate differs from the sketch above in these points.

| The sketch says | Built | Why |
|---|---|---|
| `src/main.rs` holds the values and the registration | `src/lib.rs` holds them, with a function `app`, and `src/main.rs` calls `app().main()` | A test of the crate can then ask for the same `App` that the program runs. The safety test of task 3.5 needs that |
| One `let app = app.tools(…)` line for each crate of the project | A list, `OWN`, with one entry for each. `app` applies them in turn | In a project without tools and events, the lines are gone, and Clippy then refuses what is left of the sketch. An empty list passes |
| The server's own program is not named | Its name is `mcpref-server` | Two programs with one name in a workspace give the same output file, and Cargo warns that this will become an error |
| Nothing about `cargo run` | The workspace `Cargo.toml` names the program's crate as `default-members` | `cargo run` and `cargo build` then mean the program, and not the server's sample program. `scripts/new.mjs` and `scripts/features.mjs` find the program's crate by this line |
| A project's `justfile` names the server crate among its crates | It does not | With `-p mcpref-server`, `--all-features` would turn on every feature of the server, and its tests need crates that the project may not have chosen. The server is still built for the program, with the chosen features alone. Its tests run in the template |

`scripts/check-requirements.mjs` compares the features of the program's crate with those of the server, so that
neither list can go its own way.

## The library of the server crate

Today `mcpref_server::command` and `mcpref_server::run` take no name. The values are constants in
`src/about.rs`, and three places read them: `src/cli.rs`, `src/start.rs`, and `src/features/telemetry.rs`.

- A new type `App` holds the namespace, the name, the description, the version, and the functions that
  register the project's tools and events. `command` and `run` become its methods, and `main` does what
  `src/main.rs` does today: it reads the command line, runs, and reports why it stopped. (2.2)
- `App` checks its values by the rules of `checkAnswers` in `template/setup.mjs`. A wrong value is a
  `StartError`, so the program reports it as every other start error. (2.9)
- **Built in task 3.1.** `App::new` only keeps the values, so that the program's crate needs no line for an
  error. `App::run` and `App::main` check them before anything else, and stop with the problem
  `identity-invalid`, which names the value. Three rules of `checkAnswers` are about the names of crates and
  not about what clients see, so `App` leaves them out: the names that Cargo keeps for its folders, a name
  that starts with `mcpref`, and a name from the lock file. The template's own program has the name `mcpref`.
  Rust has no list of the characters that Unicode has not given a meaning yet, so `App` does not refuse those
  in a description.
- Each feature gets the `App` in `Feature::options` and `Feature::add`. That is how the tools, the events,
  and the tracer learn what the project gave. `App::variable` gives the name of an environment variable that
  starts with the project's name, for a feature whose option can also come from the environment.
- `src/about.rs` goes. The version comes from the program's crate, because `env!("CARGO_PKG_VERSION")` in
  `src/cli.rs` would otherwise give the version of the template.
- `mcpref-server` keeps a program of its own for the template's tests, with the sample values of today.

### The dependency turns round

`src/features.rs` names `mcpref_custom::register` in its list `TOOLS`, and `src/features/events.rs` calls
`mcpref_custom_events::register`. The server's `Cargo.toml` has both crates as optional dependencies of the
features `tools` and `events`.

- The server takes these functions from `App`, and no longer names either crate. The entry for
  `mcpref_example::register` stays, because `mcpref-example` is a template crate. (2.3)
- `tests/safety.rs` in the server reads `mcpref_server::features::tools::registry()`. A copy of this test
  moves to the program's crate, so that the project's own tools are still tested for safety. The server's test
  stays for the samples.
- **Built in task 3.5.** `mcpref-custom` had a safety test of its own, which the sketch above did not count. That
  one moved: the program's test asks `app()` for every tool that the program offers, so it also reads a tool
  from a crate that the owner adds later. The types of `mcpref-tools` give every tool that writes an audit
  target, so the case in `scripts/check-template.sh` uses another fault that the safety kit finds: an argument
  without a description.

### The marks and the features that were not chosen

The marks `only:` and `end:` are in ten files of `mcpref-server` (row 5). Nothing removes a line from a
template crate any more, so they stay as comments. `src/features.rs` keeps every `#[cfg(feature = …)]` line,
and the program's crate decides which are on. (1.2, 2.4)

## Building only the project's crates

Cargo makes every path dependency inside the workspace folder a member of the workspace. So a command with
`--workspace` would build all 24 crates. The template's `justfile` uses `--workspace --all-features` for the
tests, the lint, the coverage, the documentation, and the check of the oldest Rust.

- The `justfile` of a project names, with `-p`, the project's crates and each template crate that a chosen
  feature needs. Cargo then builds those and what they need, and no crate that was not chosen. Generation
  writes the names in place of `--workspace`. The template's own `justfile` keeps `--workspace`. (2.6)
- Only the project's crates are formatted.
- The coverage limit of 90% counts the named crates, as it did when the other crates were removed.
- The lock file still names the dependencies of every template crate, and `cargo deny` reads all of them.
- **Tested in task 2.4.** The first plan named only the project's three crates. With those, the smallest
  project passed `just check`, and its build held `mcpref-core`, `mcpref-server`, and `mcpref-stdio` only.
  But a project with HTTP, skills, and prompts reached 85.57% line coverage and failed, because the tests of
  the server alone do not cover it. With every chosen crate named, the same project reached 93.89%.

## Names

| Where the name `mcpref` is today | In a project |
|---|---|
| The program, its help, and `server/discover` | The project's name, from `App` (2.8) |
| The project's own tools, such as `weather_say_hello` | The project's name, written by `scripts/new.mjs` as today (2.8) |
| The six metrics in `crates/mcpref-telemetry/src/metrics.rs`, and the attribute `service.name` of the traces | The project's name, passed at run time. `src/features/telemetry.rs` already passes the name to `Traces::new`, and since task 3.4 to `Metrics::listen` |
| The scope of the traces, `provider.tracer("mcpref")` in `crates/mcpref-telemetry/src/traces.rs` | Stays. It names the code that makes the spans, which is the template's |
| The log target `mcpref::event` in `crates/mcpref-core/src/log.rs` | Stays. It is a constant that the logging macros need at build time |
| The sample tools `mcpref_save_note` and `mcpref_list_notes` in `mcpref-example` | Stay. `mcpref-example` is a template crate. A project that does not want the samples leaves the feature off |
| The names of the crates, in `Cargo.toml` and in `use` lines | Stay |

A page lists the places where the name stays: `docs/reference/template-names.md`. Generation does not rename
that page. (2.8)

**Built in task 3.4.** `Metrics::listen` takes the prefix, and gives it to `Registry::with_prefix` of
`prometheus-client` 0.26.0. Its source shows that it writes the prefix, `_`, and the name, and adds `_total` and
the unit after that as before. So the template's own metrics have the names that they had, and no page changes
for them. A character of the prefix that a metric's name cannot hold becomes `_`. In a project, generation
writes the project's name into the page of the metrics. Two of the names, for the tasks and the events, start
like crates of the template, so generation has a rule for a name that ends in `_total`.

## The record

`template.toml` in the root of the project. The owner does not edit it.

```toml
version = "0.1.0"                 # of the template
commit = ""                       # empty when generation could not learn it
name = "weather"
namespace = "com.example"
description = "Forecasts for hikers"
features = ["stdio", "tools"]

[crates.mcpref-core]
digest = "sha256:…"               # of the whole crate

[crates.mcpref-core.files]
"Cargo.toml" = "sha256:…"
"src/lib.rs" = "sha256:…"
```

- The digest of a crate is SHA-256 over its files in the order of their paths. Each file adds its path, its
  length, and its bytes. Only files that Git does not ignore count. (3.1, 3.6)
- The record also holds a digest of each file, so that the check can name the files that differ. That makes
  the record long, and it is the price of requirement 3.2.
- The commit is known only when generation runs from a Git folder. `scripts/check-template.sh` generates from a
  plain copy, and `cargo generate` clones a repository to a temporary folder. The digests name the content in
  any case.
- **Built in task 4.1.** The first sketch had the digests of the files in one line for each crate, which TOML
  asks of a table in braces. Such a line would be thousands of characters long. Each crate now has a table
  `files` of its own, with one line for each file. The record holds the answers as they were given.
- **Tested in task 4.1.** `cargo generate` 0.26.1 gives the script a copy without `.git`, both with `--path` and
  with `--git`. So generation writes an empty `commit`. The script still asks Git, and writes the commit if a
  later `cargo generate` keeps the folder. The update learns the commit from the newer copy, which is a clone.
- **Built in task 4.2.** Build output is the folder `target` at the top of a crate. Where the project is in a Git
  repository, `git check-ignore` names the other files to leave out. Without Git, every other file counts. A
  link counts by the path that it holds, and is never followed.

## The check

`scripts/check-template-crates.mjs` is a Node script, as the other checks are. A project gets it, and the
`docs-lint` step of the project's `justfile` runs it, so `just check` does. (3.2, 3.5)

| It finds | It says |
|---|---|
| A digest that differs | The crate, and each file that was changed, added, or removed (3.2, 3.4) |
| No record, or one that it cannot read | That the record is missing, and that Git can restore it (3.3) |
| A crate that the record names, and that is gone | The crate (3.4) |
| A folder `crates/mcpref-*` that the record does not name | The folder |

In the template the script has nothing to check, because the template has no record. It says so and passes. It
knows the template by its file `cargo-generate.toml`, which no project has.

Generation and the update take the functions that read, write, and compute a record from this script, so that
all three count the same files in the same way. The script reads only a record in the form that it writes, and
refuses every other line. So a record cannot name a path outside the crates of the template.

## The update

`scripts/update-template.mjs NEWER [--dry-run]`, where `NEWER` is a folder with a newer copy of the template.

1. It stops if Git shows changes that are not committed (4.4), if the check fails (4.3), if `NEWER` has no
   `cargo-generate.toml` and `template/setup.mjs` (4.9), or if its version is not newer (4.8).
2. It lists what will change: crates that are replaced, added, and removed. With `--dry-run` it ends here. (4.5, 4.7)
3. It replaces each folder `crates/mcpref-*` whole, and writes the new record. (4.1)
4. It prints what is left for a person or an agent: the lines of the workspace `Cargo.toml` that differ between
   the two templates, and each entry of the template's changelog between the two versions that is marked as
   breaking. (4.6)

It writes nowhere else. A test compares every file outside `crates/mcpref-*` and `template.toml` before and
after. (4.2)

The script does not fetch the newer copy. The owner clones it, so the script needs no network and no credential.

**Built in tasks 5.1 and 5.2.** The script differs from the steps above in these points.

| The steps say | Built | Why |
|---|---|---|
| The lines of the workspace `Cargo.toml` that differ between the two templates | The lines that the newer template has and the project lacks, each with the project's line for the same key | A project does not hold the older template, so the script has only the newer one and the project to compare |
| Nothing about the lock file | It lists each version in the lock file of the newer template that the project's lock file lacks | The template is tested with those versions, and a project builds with `--locked` |
| "Marked as breaking" | An entry of the changelog that starts with `**Breaking`, under a version after the record's, or under no version | The changelog had no such mark. Its head now says what the mark means |
| It stops when the version is not newer | It ends with exit code 0, and says whether the version is the same or older | Nothing is wrong, and nothing changed |
| Nothing about the newer copy's files | It refuses a newer copy inside the project, and one with a link or another thing that is no plain file in a crate. It runs no code of the newer copy | A link could point outside the crate. The names of the crates and the paths of the files come from folders, and each is checked before a folder is removed |
| Nothing about a failure in the middle | It names the two Git commands that bring the project back | Everything was committed, and each crate was as the record says, so Git holds all that the update replaces |

The template renames a crate: the update removes the folder with the old name and adds the one with the new
name, and reports both. The lines of the workspace `Cargo.toml` with the new name are among those that it
lists, and the program's crate needs the new name by hand.

A crate that only the template has, and the two that take the project's name, are no crates of a project.
`scripts/check-template-crates.mjs` holds their three names. If a later template gets a fourth such crate, an
update from it adds the folder to the project. Nothing builds it there.

Two cases in `scripts/check-template.sh` were seen to fail with a copy of the script that lacked one stop each,
and the comparison of the other files with a copy that also wrote `README.md`.

### The skill

`template/project/.claude/skills/update-template/SKILL.md` goes into each project. The folder
`template/project` holds five files today, and none of them is a skill. (4.10)

The skill tells an agent to:

1. Stop if the work tree is not clean, and start a branch.
2. Run the script with `--dry-run`, show the owner the list, then run it.
3. Merge the workspace `Cargo.toml`: take the template's versions of shared dependencies, and keep the project's
   own entries.
4. Repair the project's crates where the library of the server changed, with the changelog as the guide.
5. Run `just check`, and report its real result with the output. (4.12)
6. Open a pull request. It never merges. (4.11)

## Adding to a project

`scripts/new.mjs` writes a tool into `crates/NAME-custom` and an event into `crates/NAME-custom-events`, which
stay the project's crates. For a feature it writes into `crates/NAME-server` and reads
`crates/NAME-core/src/server.rs`.

- A new feature becomes a crate of the project, and the program's crate registers it. (2.7)
- To make that possible, `App` takes extra features, as it takes the tools. This widens the library, and is
  settled when it is built.
- **Built in task 3.6.** `App::feature` takes a value that has the trait `Feature`. Such a feature joins the
  server after those of the template, and gets its options as they do. `mcpref-server` also gives out the three
  types that the trait names: `ArgMatches`, `Command`, and `ServerBuilder`. So the program's crate needs no
  other dependency. The script writes the file that joins the feature into the program's crate, and one entry
  into its list `OWN`. It also adds the new crate to the `-p` lists of a project's `justfile`, as it did since
  task 2.4, and requirement 2.7 now says so.
- Today the script finds the server by its file `src/about.rs`, which goes. It then reads the name of the
  program's crate from `default-members` in the workspace `Cargo.toml`. The first plan was the record, which
  comes only in phase 4, and which the template itself does not have.

## The template's own check

`scripts/check-template.sh` changes in four places.

| Today | From now on | Requirement |
|---|---|---|
| `git grep -nIi mcpref` fails a project that holds the word | It looks only outside `crates/mcpref-*`, and allows the names of the crates | 1.1 |
| It looks for a mark `only:` or `end:` in every file | Only outside the template crates | 1.2 |
| It expects names such as `my-smallest-tools` to be gone | It expects each template crate to be present, and compares every file with the template's by `cmp` | 1.2 |
| Nothing | It changes one byte in a template crate, and expects the step of `just check` to fail. It then updates the project from a copy of the template with a higher version, and runs `just check` | 3.7, 4.1 |

It also shows with `cargo tree` that the program of the smallest project does not contain a crate that was not
chosen. (2.4)

## Pages

- `docs/explanation/how-the-server-is-built.md`, `docs/how-to/create-a-project.md`, and
  `docs/how-to/add-a-feature.md` describe the two kinds of crates. (5.1)
- A new page, `docs/how-to/update-from-the-template.md`. (5.2)
- `CHANGELOG.md` and `README.md`. (5.3, 5.4)
- 18 pages hold the name `mcpref` (row 13). Where it names a crate, the page is now right in every project.
  Where it names the program, generation still renames it.

## Where this corrects the task list

The owner's list came before the spike. The spike and the source change it in these points.

| The list said | The source shows | So |
|---|---|---|
| Update `template/hook.rhai` | It only passes four answers on | No change |
| "Handle the `only:` markers so that removing them does not change a template crate" | With every crate present, nothing removes them | They stay |
| Give `mcpref-server` a library entry point | It has `command` and `run` already, without the owner's values | `App` wraps them |
| A thin crate holds "the registration list that is now in `src/features.rs`" | The list of features has to stay in the server, with its `cfg` lines. Only the entries for the project's crates move | Two functions move |
| Not in the list | The dependency on the custom crates, the names inside crates, `--workspace` in the `justfile`, and `scripts/new.mjs` | Tasks 2.4 and 3.1 to 3.6 |
| Record "the template's commit" | Generation may not know it | Version always, commit where known |

## Settled when built

| Question | Task |
|---|---|
| Whether `-p` keeps every crate that was not chosen out of the build, the lint, and the coverage. Settled: it does, when each chosen crate is named | 2.4 |
| Whether generation can learn the template's commit. Settled: not with `cargo generate` 0.26.1, which removes `.git` first | 4.1 |
| How `App` takes a feature that the project adds. Settled: `App::feature` | 3.6 |
| Whether the metrics can take their prefix at run time without a change to their names in the pages. Settled: they can | 3.4 |
| What the update does when the template renames a crate. Settled: it removes one folder, adds the other, and reports both | 5.1 |

## Risks

| Risk | What limits it |
|---|---|
| A project builds crates that were not chosen | Task 2.4 tested it: `-p` is enough. `scripts/check-template.sh` proves it for the smallest project on every run |
| The library of the server changes often, and each change breaks projects | It is small: one type. The changelog marks each change |
| A developer edits a template crate to fix something fast | The check fails, and names the page that says what to do |
| The update replaces a crate, and the project's crates no longer compile | The skill repairs them on a branch, and `just check` decides |
| The OCI work adds a crate while this work moves the layout | See "Order with the OCI work" |

## Order with the OCI work

The owner chose to run both in parallel. The OCI work adds a crate, edits the workspace `Cargo.toml`, and adds
entries to `mcpref-server`. Whichever stack merges second rebases onto the first. If this work merges first, the
new crate arrives as one more template crate and needs nothing else.

## Settled questions

The owner accepted these choices on 2026-12-31.

| Question | Choice | Why |
|---|---|---|
| Does a project that already exists get a path to the new layout? | No. Only new projects | Its crates are renamed and formatted, so no script can tell the owner's edits from the template's. The how-to page says how to generate anew and move the two custom crates over |
| Does publishing to a registry come later? | Yes, after the repository is public | It needs a real name in place of `mcpref`, and a version policy. In a project it then changes one dependency in the program's crate |
| Do the metrics carry the project's name? | Yes, at run time | The owner asked for the project's own name in the metrics. A fixed prefix would be simpler |
| Is `mcpref-example` a template crate? | Yes | Its tools are samples, and the tests of the server use them 16 times (row 11) |
