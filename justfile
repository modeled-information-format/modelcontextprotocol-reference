# Task runner. `just check` runs before every commit; `just gate` at the end of a phase.
set shell := ["bash", "-euo", "pipefail", "-c"]

# List recipes
default:
    @just --list

# The quick gate. Groups that do not share a build folder run at the same time.
[parallel]
check: fmt-check rust-checks coverage msrv deny scripts-lint docs-lint

# These share a build folder, so they take turns
[private]
rust-checks: lint doc-test doc-build

# Everything, with the slow checks that are not in `check`
gate: check

test:
    cargo test --workspace --all-features

# Run one test by name
test-single NAME:
    cargo test --workspace --all-features {{NAME}}

# Runs every test, and fails under 90% line coverage. Needs cargo-llvm-cov
coverage:
    cargo llvm-cov --workspace --all-features --fail-under-lines 90

# Coverage leaves out the examples in the documentation, so they run here
doc-test:
    cargo test --workspace --all-features --doc

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

lint:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

doc-build:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features

deny:
    cargo deny check

# Build on the minimum supported Rust version
msrv:
    cargo +1.95 check --workspace --all-features --target-dir target/msrv

# Workflows, action pins, and shell scripts
scripts-lint:
    actionlint
    scripts/check-pins.sh
    git ls-files -z --cached --others --exclude-standard '*.sh' '.githooks/*' | xargs -0 shellcheck

# Markdown, and that every requirement has a task
docs-lint:
    npx --yes markdownlint-cli2@0.25.0 '**/*.md' '#target' '#node_modules'
    node scripts/check-requirements.mjs

# Run the gates from Git: once per clone
hooks:
    git config core.hooksPath .githooks
