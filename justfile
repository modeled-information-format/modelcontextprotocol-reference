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
gate: check features check-new container

# Build and test with no feature, each one, and all of them
features:
    node scripts/features.mjs

# Add a working sample, with a test: `just new tool NAME` or `just new feature NAME`
new KIND NAME:
    node scripts/new.mjs {{quote(KIND)}} {{quote(NAME)}}

# Build the image for both processors, and run it with nothing but the program: `just container stdio,tools`
container FEATURES="":
    scripts/container.sh {{quote(FEATURES)}}

# Add a tool and a feature to a copy of this project, and check the copy
check-new:
    scripts/check-new.sh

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
    cargo +1.95 check --workspace --all-features --target-dir "${CARGO_TARGET_DIR:-target}/msrv"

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
