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
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}/check-new"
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

just new tool say_hello
just new tool second-one
just new event water_rose
just new feature value
just new feature odd-jobs
if ! grep -B1 '^];' crates/*-server/src/features.rs | grep -q OddJobsExtension; then
    echo "check-new: the new feature is not the last one in the list" >&2
    exit 1
fi
git add -A
refuse 3 tool say_hello
refuse 3 event water_rose
refuse 3 feature odd-jobs
just check
just features
