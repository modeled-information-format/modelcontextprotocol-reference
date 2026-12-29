# Contributing

## Set up

You need stable Rust, Rust 1.95, [`just`](https://just.systems), `cargo-llvm-cov`, `cargo-deny`,
`actionlint`, ShellCheck, and Node 22 or later. `just gate` also needs Docker.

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

If you already have a global hooks folder, each hook here runs your global hook of the same name first.

## Make a change

1. Branch from `main`. Never commit to `main`.
2. Write the change with its tests and its documentation.
3. Run `just check`. It has to pass.
4. Commit in the [Conventional Commits](https://www.conventionalcommits.org) style, signed.
5. Open a pull request. It is merged with a squash.

<!-- only: template -->
GitHub Actions is off while the repository is private, so `just check` on your computer is the gate.
<!-- end: template -->
