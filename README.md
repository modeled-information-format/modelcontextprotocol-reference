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

This is early work. **You can run a server with sample tools, and there is no template to generate
from yet.** The
[tasks](docs/specs/reference-server/tasks.md) show what is planned and what is done.

| Part | State |
|---|---|
| Workspace, checks, and decision records | Built |
| Core: discovery, versions, lists in pages, logs, and the audit log | Built |
| Tools over standard input/output, with safety tests for each tool | Built |
| Feature switches, and `just new` for a tool or a feature | Built |
| A `scratch` container for x86-64 and ARM64 | Built |
| Generating a project | Next |
| Prompts, resources, network, authorization, and extensions | Planned |

## Try it

```bash
cargo run -- stdio
```

This serves two sample tools to an MCP client on standard input and output. The one that writes stays
off until you add `--allow-writes --audit-file PATH`. See the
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
