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

This is early work. **You can generate a server with tools, resources, and prompts over standard input and output, or over HTTP.
The rest of the protocol is not there yet.** The
[tasks](docs/specs/reference-server/tasks.md) show what is planned and what is done.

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
| The official conformance suite | 33 of the 37 required scenarios pass. The other four need Sampling or Roots, which are left out |
| Authorization: metadata, tokens, scopes, and its two official extensions | Built |
| Telemetry: traces and metrics, both off by default | Built |
| Skills from a mounted content image, off by default | Built |
| Tasks for long work, off by default | Built, without status notifications, which the Rust SDK cannot send yet |
| Pages that show the result of a tool, off by default | Built |
| Server card and AI Catalog, off by default | Built |
| Events by polling and by streams, off by default | Built |
| Events by webhook, off by default | Built |
| Evidence for each requirement and each rule of the specification | [Built](docs/specs/reference-server/evidence.md) |

## Create a server

```bash
cargo generate --git https://github.com/modeled-information-format/modelcontextprotocol-reference
```

[Build your first server](docs/tutorials/first-server.md) shows every step up to a tool that a model uses, and
[Create a project](docs/how-to/create-a-project.md) explains each question. `cargo-generate` cannot bring
later fixes into a project that it created, so watch the [changelog](CHANGELOG.md).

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
just check   # before every commit
just         # list every command
```

[CONTRIBUTING.md](CONTRIBUTING.md) lists the tools you need.

## Documentation

Start at [docs/README.md](docs/README.md).

## License

[MIT](LICENSE)
