#!/usr/bin/env bash
# Checks that the workspace can be published as it is, before a release makes
# anything public. It fails, and names the crates, when a crate that is to be
# published (one without `publish = false`)
#
#   - depends on a workspace crate with `publish = false`, also optionally, or
#   - is not on crates.io at all: Trusted Publishing cannot publish a crate for
#     the first time, so the owner does that by hand with scripts/publish-crates.sh.
#
# Leaves out: Trusted Publishing linkage on crates.io (no API checks it).
#
# usage: scripts/check-publishable.sh [--report | --list]
#   --report  print what is wrong as a warning, and succeed: for a rehearsal
#   --list    print the sorted JSON array of publishable crate names and exit 0
#
# exit:  0 ok, 1 a check failed, 2 usage error, 4 missing tool or file
#
# The tests set CRATES_INDEX, CARGO_METADATA (a file), and CRATES_RETRIES.
set -euo pipefail

require_cmd() {
    command -v "$1" >/dev/null || {
        printf 'check-publishable: %s is required\n' "$1" >&2
        exit 4
    }
}

index="${CRATES_INDEX:-https://index.crates.io}"
mode="check"
level="error"
case "${1:-}" in
"") ;;
--report)
    mode="report"
    level="warning"
    ;;
--list)
    mode="list"
    ;;
*)
    printf 'usage: %s [--report | --list]\n' "$0" >&2
    exit 2
    ;;
esac

if [ "$#" -gt 1 ]; then
    printf 'usage: %s [--report | --list]\n' "$0" >&2
    exit 2
fi

require_cmd jq
if [ -n "${CARGO_METADATA:-}" ]; then
    if [ ! -f "$CARGO_METADATA" ]; then
        printf 'check-publishable: metadata file not found: %s\n' "$CARGO_METADATA" >&2
        exit 4
    fi
    metadata="$(<"$CARGO_METADATA")"
else
    require_cmd cargo
    metadata="$(cargo metadata --no-deps --locked --format-version 1)"
fi

publishable_json="$(jq -c '[.packages[] | select(.publish != []) | .name] | sort' <<<"$metadata")"

if [ "$mode" = "list" ]; then
    printf '%s\n' "$publishable_json"
    exit 0
fi

require_cmd curl

problems=0
problem() {
    problems=$((problems + 1))
    # GitHub Actions shows a line of this form on the page of the run.
    printf '::%s::%s\n' "$level" "$1"
}

# The folder of a crate in the index: https://doc.rust-lang.org/cargo/reference/registry-index.html
place() {
    local name lower
    name="$1"
    lower="$(printf '%s' "$name" | tr '[:upper:]' '[:lower:]')"
    case "${#lower}" in
    1 | 2) printf '%s/%s\n' "${#lower}" "$lower" ;;
    3) printf '3/%s/%s\n' "${lower:0:1}" "$lower" ;;
    *) printf '%s/%s/%s\n' "${lower:0:2}" "${lower:2:2}" "$lower" ;;
    esac
}

# Cargo leaves out a development dependency without a version ("*") when it packages.
blocked="$(jq -r '
    [.packages[] | select(.publish == []) | .name] as $kept
    | .packages[] | select(.publish != []) | .name as $crate
    | [.dependencies[]
        | select(.path != null and (.kind != "dev" or .req != "*"))
        | .name | select(IN($kept[]))]
    | unique[] | "\($crate) \(.)"' <<<"$metadata")"

while IFS=' ' read -r crate dependency; do
    [ -n "$crate" ] || continue
    problem "${crate} depends on ${dependency}, which has publish = false: crates.io refuses ${crate}"
done <<<"$blocked"

names="$(jq -r '.[]' <<<"$publishable_json")"
if [ -z "$names" ]; then
    problem "no crate of the workspace is publishable"
else
    while IFS= read -r name; do
        [ -n "$name" ] || continue
        path="$(place "$name")"
        code="$(curl --silent --show-error --output /dev/null --write-out '%{http_code}' \
            --user-agent modelcontextprotocol-reference-release-check --max-time 30 \
            --retry "${CRATES_RETRIES:-4}" --retry-connrefused "${index}/${path}")" || code="no answer"
        case "$code" in
        200) ;;
        404) problem "${name} is not on crates.io, and this workflow cannot publish a crate for the first time" ;;
        *) problem "cannot tell if ${name} is on crates.io (${code}): check the connection and https://status.crates.io, then run this again" ;;
        esac
    done <<<"$names"
fi

if [ "$problems" -eq 0 ]; then
    printf 'every crate to publish can be published\n'
    exit 0
fi
printf '%d problem(s). See "Publish a new crate for the first time" in docs/how-to/release.md\n' "$problems"
[ "$mode" = "report" ]
