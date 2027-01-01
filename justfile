# Task runner. Three levels of checks, each one longer and run less often than the one before:
# `just check` before every commit, `just gate` at the end of a phase, `just release` before a release.
set shell := ["bash", "-euo", "pipefail", "-c"]

# A `just` that a recipe starts prints the time of each recipe that it runs
export JUST_TIME := "true"

# List recipes
default:
    @just --list

# Before every commit. Groups that do not share a build folder run at the same time.
[parallel]
check: fmt-check rust-checks scripts-lint docs-lint

# These share a build folder, so they take turns
[private]
rust-checks: lint test

# At the end of a phase: `check`, and the checks that take minutes. Each step prints its time
gate:
    just check coverage doc-test msrv deny doc-build
    # only: template
    just conformance
    # end: template
    just features --ends

# Before a release only: `gate`, and the checks that take longest
release: gate
    just features
    just container
    # only: content-oci-fetch
    # The fetch with the real skopeo. Needs skopeo, cosign, and Docker with the image registry:2
    cargo test --locked -p mcpref-content-oci --features fetch --test fetch_real -- --ignored
    # end: content-oci-fetch
    # only: template
    just check-new template
    # What shows that each requirement is met
    node scripts/check-requirements.mjs --show
    # end: template

# Build and test with no feature, each one, and all of them. `--ends` takes only the first and the last
features *OPTIONS:
    node scripts/features.mjs {{OPTIONS}}

# Add a working sample, with a test: `just new tool NAME`, `just new event NAME`, or `just new feature NAME`
new KIND NAME:
    node scripts/new.mjs {{quote(KIND)}} {{quote(NAME)}}

# Build the image for both processors, and run it with nothing but the program: `just container stdio,tools`
container FEATURES="":
    scripts/container.sh {{quote(FEATURES)}}

# only: template
# Add a tool, an event, and a feature to a copy of this project, and check the copy
check-new:
    scripts/check-new.sh

# Run the official conformance suite. Needs Node
conformance:
    node scripts/conformance.mjs

# Ask a model ten questions through Claude Code. Needs an account: `just evaluate --model haiku`
evaluate *OPTIONS:
    node scripts/evaluate.mjs {{OPTIONS}}

# Generate five projects, and run each one's own checks
template:
    scripts/check-template.sh
# end: template

# In a project, each line below names its crates with `-p`. `just new feature` adds its crate to them. Add a
# crate that you make by hand to each line too, or no check builds it, and its tests never run.

# Runs every test. The examples in the documentation take long to build, so `gate` runs them, as `doc-test`
test:
    cargo test --workspace --all-features --lib --bins --tests

# Run one test by name
test-single NAME:
    cargo test --workspace --all-features {{NAME}}

# Runs every test, and fails under 90% line coverage. Needs cargo-llvm-cov
coverage:
    cargo llvm-cov --workspace --all-features --fail-under-lines 90

# Only the examples in the documentation. `test` and `coverage` leave them out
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
    cargo +1.95 check --workspace --all-features --target-dir "$(scripts/build-folder.sh)/msrv"

# Workflows, action pins, the Git hooks, and shell scripts
scripts-lint:
    actionlint
    scripts/check-pins.sh
    scripts/check-hooks.sh
    git ls-files -z --cached --others --exclude-standard '*.sh' '.githooks/*' | xargs -0 shellcheck

# The form of every Markdown page, and the crates of the template
docs-lint:
    npx --yes markdownlint-cli2@0.25.0 '**/*.md' '#target' '#node_modules'
    # Each crate of the template is as the record says. The template itself has no record
    node scripts/check-template-crates.mjs
    # only: template
    # Every requirement has a task
    node scripts/check-requirements.mjs
    # end: template

# Run `check` from Git at each commit and merge: once per clone
hooks:
    git config core.hooksPath .githooks
