#!/usr/bin/env bash
# Adds a tool, an event, and a feature to a copy of this project, and runs the copy's own checks. Also checks that
# a name that cannot be used is refused and changes nothing.
#
# usage: scripts/check-new.sh
# exit:  0 ok, 1 a check failed
set -euo pipefail
cd "$(dirname "$0")/.."

copy="$(mktemp -d)"
trap 'rm -rf "$copy"' EXIT
git ls-files -z --cached --others --exclude-standard |
    while IFS= read -r -d '' file; do [ ! -e "$file" ] || printf '%s\0' "$file"; done |
    tar --null -T - -cf - | tar -xf - -C "$copy"
# The copy's scripts ask Git which files there are.
git -C "$copy" init -q
CARGO_TARGET_DIR="$(scripts/build-folder.sh)/check-new"
export CARGO_TARGET_DIR
# The copy is at a new path each time, and a coverage report counts the test programs of an older copy too.
rm -rf "$CARGO_TARGET_DIR/llvm-cov-target"
cd "$copy"
git add -A

refuse() {
    local want="$1" got=0
    shift
    node scripts/new.mjs "$@" >/dev/null 2>&1 || got=$?
    if [ "$got" -ne "$want" ] || git status --porcelain | grep -qv '^A '; then
        echo "check-new: 'new $*' gave $got and not $want, or changed a file" >&2
        exit 1
    fi
}
refuse 2
refuse 2 tool
refuse 2 thing name
refuse 2 tool Bad.Name
refuse 2 tool 'a; rm -rf x'
refuse 2 tool async
refuse 2 tool register
refuse 2 tool main
refuse 2 event main
refuse 2 event register
refuse 2 feature logging
refuse 2 feature default
refuse 3 feature core

# Adds something, and compares the files that changed with those that may.
add() {
    local want="$1" got
    shift
    just new "$@"
    got="$(git status --porcelain --untracked-files=all | { grep -v '^A ' || true; } | cut -c4- | LC_ALL=C sort | xargs)"
    if [ "$got" != "$want" ]; then
        echo "check-new: 'new $*' changed '$got', and not '$want'" >&2
        exit 1
    fi
}
# One new file, and one line in one other.
add_line() {
    local list="$1/lib.rs"
    add "$list $1/$2.rs" "${@:3}"
    if [ "$(git diff --numstat -- "$list" | cut -f1,2)" != "$(printf '1\t0')" ]; then
        echo "check-new: 'new ${*:3}' changed more than one line in $list" >&2
        exit 1
    fi
    git add -A
}
add_feature() {
    # Only the program's crate and the new one change. No crate of the template does.
    local program=crates/mcpref new="crates/mcpref-$1"
    add "Cargo.toml $(printf '%s\n' "$new/Cargo.toml" "$new/src/lib.rs" "$new/tests/$2.rs" "$program/Cargo.toml" \
        "$program/src/lib.rs" "$program/src/$2.rs" | LC_ALL=C sort | xargs)" feature "$1"
    git add -A
}
add_line crates/mcpref-custom/src say_hello tool say_hello
add_line crates/mcpref-custom/src second_one tool second-one
add_line crates/mcpref-custom-events/src water_rose event water_rose
add_feature value value
add_feature odd-jobs odd_jobs
if ! grep -B1 '^];' crates/mcpref/src/lib.rs | grep -q OddJobsExtension; then
    echo "check-new: the new feature is not the last one in the list" >&2
    exit 1
fi
refuse 3 tool say_hello
refuse 3 event water_rose
refuse 3 feature odd-jobs
just gate
