---
id: fcf87218-4008-450e-91ff-095676e1a464
type: procedural
created: '2026-12-29T13:22:31Z'
modified: '2027-01-01T00:50:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to add a feature"
description: "Add a crate that can be turned on and off, such as an extension."
tags:
  - how-to
  - mcp
  - add-a-feature
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /how-to/add-a-tool.md
  - type: relates-to
    target: /explanation/how-the-server-is-built.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /how-to/serve-over-http.md
  - type: relates-to
    target: /how-to/update-from-the-template.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to add a feature"
  entity_type: how-to-guide
---

# How to add a feature

Do this when the server needs something that you can turn on and off, such as an extension with methods of its own.
Each feature is a crate.

<!-- only: tools -->
For a tool, see [Add a tool](add-a-tool.md) instead.
<!-- end: tools -->

## Prerequisites

- The tools that [CONTRIBUTING.md](../../CONTRIBUTING.md) lists
- A terminal in the root folder of the project
- For an extension, a domain that you control, for the prefix of its name

## Steps

1. Create the feature:

   ```bash
   just new feature odd-jobs
   ```

   This makes the crate `crates/mcpref-odd-jobs`, with one sample method and a test. It also adds the
   Cargo feature `odd-jobs`, which is off by default, to the program's crate, `crates/mcpref`. There the file
   `src/odd_jobs.rs` joins the feature to the program, and the list `OWN` in `src/lib.rs` names it.
   The command changes no crate of the template.
   The command refuses a name that a feature of the template has, also when your project left that feature out.
2. Edit `crates/mcpref-odd-jobs/src/lib.rs`. Do not change `mcpref-core`, `mcpref-server`, or another feature's crate.
   [Why the server is built from small crates](../explanation/how-the-server-is-built.md#a-core-that-nobody-has-to-edit) says why.
   The name of an extension needs a prefix that you control, such as `com.example/odd-jobs`. Each part of the
   prefix starts with a letter. Otherwise the server does not start.
3. If the feature has options for the command line, add them in
   `crates/mcpref/src/odd_jobs.rs`, with the `options` function of the `Feature` trait. For an option that can
   also come from the environment, `App::variable` gives the name of the variable.
   [Command line](../reference/command-line.md) lists the options that exist already.
4. If it needs another feature, name that one in its line under `[features]` in
   `crates/mcpref/Cargo.toml`.
5. Check it with every other feature, and then by itself:

   ```bash
   just check
   just features
   ```

When both commands end without an error, the feature works by itself and with the others. It stays off until you name
it in a build.

The new crate is one of the project's crates, as the program's crate is. A project that was made from the template also
holds the template's crates, whose names start like `mcpref-core`. `just check` fails there when one of those differs from
the record `template.toml`, and an [update from the template](update-from-the-template.md) replaces them. So code that you
put into your own crates is never overwritten.

In a project that was made from the template, the `justfile` names each crate that the checks build, with `-p`.
`just new feature` adds the new crate there. If you make a crate by hand, add `-p` and its name to each of those
lines yourself. Otherwise no check builds the crate, and its tests never run.

To run the program with it:

<!-- only: stdio -->
```bash
cargo run --features odd-jobs -- stdio
```
<!-- end: stdio -->

<!-- only: http -->
Over HTTP:

```bash
cargo run --features odd-jobs,http -- http
```

<!-- only: input -->
With the feature `input` it also needs a key. See [Serve clients over HTTP](serve-over-http.md#try-it-on-this-computer).
<!-- end: input -->
<!-- only: server-card -->
With the feature `server-card` it also needs `--public-url http://localhost:8080/mcp`.
<!-- end: server-card -->
<!-- end: http -->
