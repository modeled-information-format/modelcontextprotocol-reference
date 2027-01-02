# Task runner. Three levels of checks, each one longer than the one before, and each holds the one before it:
# `just check`, `just gate`, `just release`.
set shell := ["bash", "-euo", "pipefail", "-c"]

# A `just` that a recipe starts prints the time of each recipe that it runs
export JUST_TIME := "true"

# List recipes
default:
    @just --list

# The format, the lints, the tests, and the form of the pages and the scripts. Groups that do not share a build
# folder run at the same time.
[parallel]
check: fmt-check rust-checks scripts-lint docs-lint

# These share a build folder, so they take turns
[private]
rust-checks: lint test

# `check`, and the checks that take minutes. Each step prints its time
gate:
    just check coverage doc-test msrv deny doc-build
    # only: template
    just conformance check-versions test-release-check
    # end: template
    just features --ends

# `gate`, and the checks that take longest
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

# Check that every mcpref-* pin in Cargo.toml has the workspace version
check-versions:
    @awk -F'"' '/^\[/ { table = $1 } \
        /^version *=/ && table == "[workspace.package]" { version = $2 } \
        /^version *=/ && table ~ /^\[workspace\.dependencies\.mcpref-/ { pin[table] = $2 } \
        END { \
            for (table in pin) { n++; if (pin[table] != version) { print table " has " pin[table] ", not " version; bad = 1 } } \
            if (!n || version == "") { print "no version or no pin found"; bad = 1 } \
            if (!bad) print "all " n " pins have the version " version; \
            exit bad }' Cargo.toml

# Check that every reusable crate can be published to crates.io
check-publishable:
    scripts/check-publishable.sh

# Test check-publishable with invented crates, without the network
test-release-check:
    scripts/check-publishable.test.sh

# Publish the reusable template crates to crates.io (try `--dry-run` first)
publish-crates *OPTIONS:
    scripts/publish-crates.sh {{OPTIONS}}

# Generate five projects, and run each one's own checks
template:
    scripts/check-template.sh
# end: template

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

# Workflows, action pins, and shell scripts
scripts-lint:
    actionlint
    scripts/check-pins.sh
    git ls-files -z --cached --others --exclude-standard '*.sh' | xargs -0 shellcheck

# The form of every Markdown page
docs-lint:
    npx --yes markdownlint-cli2@0.25.0 '**/*.md' '#target' '#node_modules'
    # only: template
    # Every requirement has a task
    node scripts/check-requirements.mjs
    # end: template
