<p align="center">
  <img src=".github/social-preview.png" width="860"
       alt="modelcontextprotocol-reference, a Rust template for MCP servers. The chevron-M mark and the
            name on a dark field, the line One crate for each feature. Keep only what you need, and four
            parts: core, transports, extensions, and mounted content.">
</p>

# modelcontextprotocol-reference

[![Rust 1.95+](https://img.shields.io/badge/rust-1.95%2B-dea584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

A template for [Model Context Protocol](https://modelcontextprotocol.io) (MCP) servers in Rust. Each
feature is a crate, so your server contains only the ones you choose.

**It covers revision 2026-07-28 of the specification only, without the deprecated features.** Many
clients do not support that revision yet, and they cannot use a server built from this template.

## Status

**Every planned part of the template is built, and there is no release yet.** The parts are in the table. The
[tasks](docs/specs/reference-server/tasks.md) show how they were made.

| Part | State |
|---|---|
| Workspace, checks, and decision records | Built |
| Core: discovery, versions, lists in pages, logs, and the audit log | Built |
| Tools over standard input/output, with safety tests for each tool | Built |
| Feature switches, and `just new` for a tool, an event, or a feature | Built |
| A `scratch` container for x86-64 and ARM64 | Built |
| Generating a project with only the features you choose | Built |
| Resources and prompts from a mounted content image, and completion | Built |
| Questions to the user, and subscriptions to changes | Built |
| Streamable HTTP, with health checks | Built |
| The official conformance suite | 33 of the 37 required scenarios pass, one of them with a warning. The other four need Sampling or Roots, which are left out. The [design](docs/specs/reference-server/design.md#known-gaps-in-the-conformance-suite) lists them |
| Authorization: metadata, tokens, scopes, and its two official extensions | Built |
| Telemetry: traces and metrics | Built |
| Skills from a mounted content image | Built |
| Tasks for long work | Built, without status notifications, which the Rust SDK cannot send yet |
| Pages that show the result of a tool | Built |
| Server card and AI Catalog | Built |
| Events by polling and by streams | Built |
| Events by webhook | Built |
| Evidence for each requirement and each rule of the specification | [Built](docs/specs/reference-server/evidence.md) |

In this repository, `stdio`, `tools`, `resources`, `prompts`, and `example` are on by default, and all other features are
off. A project that you generate has the ones that you choose.

## Create a server

```bash
cargo generate --git https://github.com/modeled-information-format/modelcontextprotocol-reference
```

[Build your first server](docs/tutorials/first-server.md) shows every step up to a tool that a model uses, and
[Create a project](docs/how-to/create-a-project.md) explains each question. A project holds only its own crates
and pulls the template's published `mcpref-*` crates from crates.io, so taking later fixes is a Cargo update:
[Take an update from the template](docs/how-to/update-from-the-template.md) shows how, and the
[changelog](CHANGELOG.md) says what each version changes.

## Try the template itself

```bash
cargo run -- stdio
```

This serves two sample tools to an MCP client on standard input and output. The one that writes stays
off until you add `--allow-writes --audit-file PATH`. To serve the sample files too, one of which
is a skill, use `cargo run --features skills -- stdio --content content`. See the
[command line](docs/reference/command-line.md).

## Development

```bash
just check   # the format, the lints, and the tests
just gate    # check, then coverage and the checks that take minutes
just release # gate, then the checks that take longest
just         # list every command
```

[CONTRIBUTING.md](CONTRIBUTING.md) lists the tools you need.

## Documentation

Start at [docs/README.md](docs/README.md).

## License

[MIT](LICENSE)
