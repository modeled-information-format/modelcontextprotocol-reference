#!/usr/bin/env bash
# Publish the reusable template crates (all crates/mcpref-* except
# mcpref-conformance, mcpref-custom, and mcpref-custom-events) to crates.io
# from a temporary staged copy. Leaves repository Cargo.toml files untouched,
# skips crate versions already present in the crates.io index, and relies on
# Cargo's native workspace publishing for dependency order.
#
# usage: scripts/publish-crates.sh [--dry-run] [--allow-dirty] [--no-verify]
#                                  [--exclude CRATE]... [--registry NAME] [--yes]
# exit:  0 ok, 2 usage, 3 refused/cancelled, 4 missing tool or file, 5 target failed
set -euo pipefail

usage() {
    cat <<'EOF'
usage: scripts/publish-crates.sh [OPTIONS]

Publish the reusable template crates to crates.io from a temporary staged copy.
Excludes mcpref, mcpref-conformance, mcpref-custom, and mcpref-custom-events.
Repository Cargo.toml files keep `publish = false` and are never modified.

Authenticate before a live publish with `cargo login` or CARGO_REGISTRY_TOKEN.

Options:
  --dry-run          Run cargo publish --dry-run without uploading (default: off)
  --allow-dirty      Stage from the working tree with uncommitted changes (default: off)
  --no-verify        Pass --no-verify to cargo publish (default: off)
  --exclude CRATE    Exclude an additional crate; repeat for multiple crates
  --registry NAME    Publish to a named Cargo registry instead of crates.io
  --yes              Skip interactive confirmation (required when stdin is not a terminal)
  -h, --help         Show this help text

Exit codes:
  0  ok (published, dry-run passed, or all crates already published)
  2  usage error
  3  refused (dirty working tree, non-interactive without --yes, or cancelled)
  4  missing tool or file
  5  registry query or cargo publish failed
EOF
}

require_cmd() {
    command -v "$1" >/dev/null || {
        printf 'publish-crates: %s is required\n' "$1" >&2
        exit 4
    }
}

in_list() {
    local needle="$1"
    shift
    local item
    for item in "$@"; do
        if [ "$item" = "$needle" ]; then
            return 0
        fi
    done
    return 1
}

is_published_on_crates_io() {
    local crate="$1"
    local version="$2"
    local body="$3"
    local lower path code
    lower="$(printf '%s' "$crate" | tr '[:upper:]' '[:lower:]')"
    case "${#lower}" in
        1) path="1/$lower" ;;
        2) path="2/$lower" ;;
        3) path="3/${lower:0:1}/$lower" ;;
        *) path="${lower:0:2}/${lower:2:2}/$lower" ;;
    esac
    if ! code="$(curl -sS -A "modelcontextprotocol-reference-publish-crates/1.0" \
        -o "$body" -w '%{http_code}' "https://index.crates.io/$path")"; then
        printf 'publish-crates: failed to query crates.io index for %s\n' "$crate" >&2
        exit 5
    fi
    if [ "$code" = "404" ]; then
        return 1
    fi
    if [ "$code" != "200" ]; then
        printf 'publish-crates: crates.io index returned HTTP %s for %s\n' "$code" "$crate" >&2
        exit 5
    fi
    jq -s -e --arg v "$version" 'any(.[]; .vers == $v)' "$body" >/dev/null
}

dry_run=0
allow_dirty=0
no_verify=0
assume_yes=0
registry=""
extra_excludes=()

while [ "$#" -gt 0 ]; do
    case "$1" in
        --dry-run) dry_run=1 ;;
        --allow-dirty) allow_dirty=1 ;;
        --no-verify) no_verify=1 ;;
        --yes) assume_yes=1 ;;
        --exclude)
            if [ "$#" -lt 2 ] || [ -z "$2" ]; then
                printf 'publish-crates: --exclude requires a crate name\n' >&2
                exit 2
            fi
            extra_excludes+=("$2")
            shift
            ;;
        --registry)
            if [ "$#" -lt 2 ] || [ -z "$2" ]; then
                printf 'publish-crates: --registry requires a registry name\n' >&2
                exit 2
            fi
            registry="$2"
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            printf 'publish-crates: unknown option: %s\n' "$1" >&2
            usage >&2
            exit 2
            ;;
    esac
    shift
done

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

require_cmd cargo
if [ "$allow_dirty" -eq 0 ]; then
    require_cmd git
fi
if [ -z "$registry" ]; then
    require_cmd curl
    require_cmd jq
fi

if [ "$allow_dirty" -eq 0 ]; then
    dirty="$(git status --porcelain)"
    if [ -n "$dirty" ]; then
        printf 'publish-crates: working tree has uncommitted changes; commit them or pass --allow-dirty\n' >&2
        exit 3
    fi
fi

version="$(scripts/manifest-version.sh)"
target_dir="$(scripts/build-folder.sh)"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

if [ "$allow_dirty" -eq 0 ]; then
    git archive HEAD -- Cargo.toml Cargo.lock README.md LICENSE crates | tar -x -C "$work"
else
    cp -R Cargo.toml Cargo.lock README.md LICENSE crates "$work/"
    find "$work/crates" -name target -type d -prune -exec rm -rf {} +
    find "$work/crates" -name .DS_Store -delete
fi

excludes=(mcpref mcpref-conformance mcpref-custom mcpref-custom-events ${extra_excludes[@]+"${extra_excludes[@]}"})
to_publish=()
skipped=()
index_body="$work/index.jsonl"

for dir in "$work"/crates/mcpref-*; do
    [ -d "$dir" ] || continue
    crate="$(basename "$dir")"
    if in_list "$crate" "${excludes[@]}"; then
        continue
    fi
    if [ -z "$registry" ] && is_published_on_crates_io "$crate" "$version" "$index_body"; then
        skipped+=("$crate")
        excludes+=("$crate")
        continue
    fi
    manifest="$dir/Cargo.toml"
    sed -i.bak '/^publish = false$/d' "$manifest"
    rm -f "$manifest.bak"
    to_publish+=("$crate")
done

if [ "${#skipped[@]}" -gt 0 ]; then
    printf 'Skipped %d already-published crate(s) at %s: %s\n' \
        "${#skipped[@]}" "$version" "${skipped[*]}"
fi

if [ "${#to_publish[@]}" -eq 0 ]; then
    printf 'ok: all selected crates are already published at version %s\n' "$version"
    exit 0
fi

action="publish"
if [ "$dry_run" -eq 1 ]; then
    action="dry-run"
fi
target_label="${registry:-crates.io}"

printf 'Ready to %s %d crate(s) at version %s to %s:\n' \
    "$action" "${#to_publish[@]}" "$version" "$target_label"
printf '  %s\n' "${to_publish[@]}"

if [ "$dry_run" -eq 0 ] && [ "$assume_yes" -eq 0 ]; then
    if [ ! -t 0 ]; then
        printf 'publish-crates: refusing to publish non-interactively without --yes (or pass --dry-run)\n' >&2
        exit 3
    fi
    printf 'Publish %d crate(s) at version %s to %s? Publishing cannot be undone. [y/N] ' \
        "${#to_publish[@]}" "$version" "$target_label" >&2
    IFS= read -r reply
    case "$reply" in
        y|Y|yes|YES) ;;
        *)
            printf 'publish-crates: cancelled\n' >&2
            exit 3
            ;;
    esac
fi

cmd=(cargo publish --manifest-path "$work/Cargo.toml" --workspace --allow-dirty --target-dir "$target_dir")
for crate in "${excludes[@]}"; do
    cmd+=(--exclude "$crate")
done
if [ "$dry_run" -eq 1 ]; then
    cmd+=(--dry-run)
fi
if [ "$no_verify" -eq 1 ]; then
    cmd+=(--no-verify)
fi
if [ -n "$registry" ]; then
    cmd+=(--registry "$registry")
fi

if ! "${cmd[@]}"; then
    if [ "$dry_run" -eq 0 ]; then
        printf 'publish-crates: cargo publish failed; if %s rate-limited the run, re-run later to skip already-published crates and resume\n' "$target_label" >&2
    fi
    exit 5
fi
