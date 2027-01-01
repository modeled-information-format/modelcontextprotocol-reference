# mcpref

DESCRIPTION

A [Model Context Protocol](https://modelcontextprotocol.io) (MCP) server in Rust. It covers revision
2026-07-28 of the specification only, so older clients cannot use it.

## Run it

<!-- only: stdio -->
```bash
cargo run -- stdio
```

This serves one client on standard input and output.
<!-- end: stdio -->
<!-- only: http -->
To serve many clients, see [how to serve them over HTTP](docs/how-to/serve-over-http.md).
<!-- end: http -->

See the
[command line](docs/reference/command-line.md), and [how to run it in a container](docs/how-to/run-in-a-container.md).

## Develop

```bash
just check                # the format, the lints, and the tests
just gate                 # check, then coverage and the checks that take minutes
just release              # gate, then the checks that take longest
# only: events
just new event NAME       # add an event that clients can hear of
# end: events
just new feature NAME     # add an extension
just                      # list every command
```

<!-- only: tools -->
To give the server something new to do, [add a tool](docs/how-to/add-a-tool.md).
<!-- end: tools -->
<!-- only: content -->
To serve files, [put them in the folder `content`](docs/how-to/mount-content.md).
<!-- end: content -->

[CONTRIBUTING.md](CONTRIBUTING.md) lists the tools you need. [docs/README.md](docs/README.md) lists every page.

## First steps

- Set `repository` in `Cargo.toml`, so that error messages link to your own pages.
- Put a contact in `SECURITY.md`.
- Check `LICENSE`. This project was made from a template under the MIT license, and its notice has to stay.

This project was made with `cargo generate` from
[modelcontextprotocol-reference](https://github.com/modeled-information-format/modelcontextprotocol-reference).
To get its later fixes, [take an update from the template](docs/how-to/update-from-the-template.md).

## License

[MIT](LICENSE)
