# Contributing

## Set up

There are three levels of checks. Each one is longer than the one before, and runs less often.

| Command | Run it | It holds | It needs |
|---|---|---|---|
| `just check` | Before every commit, and after each batch of fixes | The format, the lints, the tests without the examples in the documentation, and the form of the pages and the scripts | [`rustup`](https://rustup.rs) with stable Rust, [`just`](https://just.systems), `actionlint`, ShellCheck, Node 22 or later, and the internet |
| `just gate` | When a piece of work is complete, and once before a pull request is published | `check`, then coverage of at least 90% of the lines, the minimum Rust version, the licences, the examples in the documentation, the documentation build, and two feature sets: no feature, and all of them | Also Rust 1.95, `cargo-llvm-cov` with the Rust component `llvm-tools`, and `cargo-deny` |
| `just release` | Before a release, and at no other time | `gate`, then every feature alone, and the container | Also `openssl` if you have the feature `auth` or `input`, and a Docker that can run programs for both x86-64 and ARM64 |

`just gate` and `just release` print how long each step took. When a step fails, correct the fault, and then run
that step, each step that the correction could change, and the steps that had not run yet. Do not start again
from the top. Only `just release` needs one complete run, on the commit to be released. Run it when you create the pull
request of the release, and put its result in that pull request.

<!-- only: template -->
In this template, `just gate` also runs the official conformance suite. `just release` also adds a tool, an event, and
a feature to a copy of the template, generates five projects, and runs the checks of each. It needs `cargo-generate`
0.26 or later, and takes an hour or more.

`just evaluate` is not part of a gate. It asks a model the ten questions in `evaluation/questions.xml` through
[Claude Code](https://code.claude.com/docs), and compares the answers. That needs an account and costs usage. Run it
when you change what a client reads, such as descriptions, lists, or error messages.
<!-- end: template -->

Then turn on the Git hooks, once for each clone:

```bash
just hooks
```

They run `just check` before each commit and each merge. Nothing runs at a push: the CI workflow runs `just gate`.
If you already have a global hooks folder, each hook here runs your global hook of the same name first. A global
hook of another name, such as `pre-push`, no longer runs in this clone.

## Make a change

1. Branch from `main`. Never commit to `main`.
2. Write the change with its tests and its documentation.
3. Run `just check`. It has to pass.
4. Commit in the [Conventional Commits](https://www.conventionalcommits.org) style, signed.
5. Open a pull request. It is merged with a squash.

<!-- only: template -->
Name the [requirements](docs/specs/reference-server/requirements.md) that the change meets in the pull request.

GitHub Actions is off while the repository is private, so the checks on your computer are the only ones. Run
`just gate` at the end of each phase.
<!-- end: template -->
