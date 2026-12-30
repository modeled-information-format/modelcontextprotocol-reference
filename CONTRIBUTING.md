# Contributing

## Set up

You need [`rustup`](https://rustup.rs) with stable Rust and Rust 1.95, [`just`](https://just.systems), `cargo-llvm-cov`
with the Rust component `llvm-tools`, `cargo-deny`, `actionlint`, ShellCheck, and Node 22 or later. `just check`
also needs the internet.

`just gate` also needs `openssl` if you have the feature `auth` or `input`, and a Docker that can run programs for both x86-64 and ARM64.

<!-- only: template -->
In this template, `just gate` needs `cargo-generate` 0.26 or later as well.

`just evaluate` is not part of a gate. It asks a model the ten questions in `evaluation/questions.xml` through
[Claude Code](https://code.claude.com/docs), and compares the answers. That needs an account and costs usage. Run it
when you change what a client reads, such as descriptions, lists, or error messages.
<!-- end: template -->

Then turn on the Git hooks, once for each clone:

```bash
just hooks
```

They check the format and the lints at each commit, and run `just check` before each push and merge, so a push takes a
while. If you already have a global hooks folder, each hook here runs your global hook of the same name first.

## Make a change

1. Branch from `main`. Never commit to `main`.
2. Write the change with its tests and its documentation.
3. Run `just check`. It has to pass.
4. Commit in the [Conventional Commits](https://www.conventionalcommits.org) style, signed.
5. Open a pull request. It is merged with a squash.

<!-- only: template -->
Name the [requirements](docs/specs/reference-server/requirements.md) that the change meets in the pull request.

GitHub Actions is off while the repository is private, so `just check` on your computer is the gate.
<!-- end: template -->
