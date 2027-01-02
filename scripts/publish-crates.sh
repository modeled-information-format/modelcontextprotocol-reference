#!/usr/bin/env bash
# Publish the reusable template crates (all crates/mcpref-* except
# mcpref-conformance, mcpref-custom, and mcpref-custom-events) to crates.io
# from a temporary staged copy. Leaves repository Cargo.toml files untouched,
# skips crate versions already present in the crates.io index, publishes in
# topological dependency order, and automatically waits out crates.io HTTP 429
# rate limits (such as the 10-minute new-crate throttle) until every crate is
# published.
#
# usage: scripts/publish-crates.sh [--dry-run] [--allow-dirty] [--no-verify]
#                                  [--exclude CRATE]... [--registry NAME]
#                                  [--retry-delay SECONDS] [--crate-delay SECONDS]
#                                  [--max-retries N] [--yes]
# exit:  0 ok, 2 usage, 3 refused/cancelled, 4 missing tool or file, 5 target failed
set -euo pipefail

usage() {
    cat <<'EOF'
usage: scripts/publish-crates.sh [OPTIONS]

Publish the reusable template crates to crates.io from a temporary staged copy.
Excludes mcpref, mcpref-conformance, mcpref-custom, and mcpref-custom-events.
Repository Cargo.toml files keep `publish = false` and are never modified.

In live mode, crates are published one by one in topological dependency order.
When crates.io returns HTTP 429 (rate limit), the script parses the
"Please try again after ..." timestamp (or falls back to --retry-delay),
sleeps until then, and retries until all crates are published.

Authenticate before a live publish with `cargo login` or CARGO_REGISTRY_TOKEN.

Options:
  --dry-run              Verify packaging and resolution without uploading (default: off)
  --allow-dirty          Stage from the working tree with uncommitted changes (default: off)
  --no-verify            Pass --no-verify to cargo publish (default: off)
  --exclude CRATE        Exclude an additional crate; repeat for multiple crates
  --registry NAME        Publish to a named Cargo registry instead of crates.io
  --retry-delay SECONDS  Fallback wait after HTTP 429 when no timestamp is parsed (default: 610)
  --crate-delay SECONDS  Seconds to pause between successful crate publishes (default: 5)
  --max-retries N        Max rate-limit retries per crate; 0 means unlimited (default: 10)
  --yes                  Skip interactive confirmation (required when stdin is not a terminal)
  -h, --help             Show this help text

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

is_nonneg_int() {
    case "$1" in
        ''|*[!0-9]*) return 1 ;;
        *) return 0 ;;
    esac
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

# Print selected crates in topological dependency order (dependencies first),
# including dev-dependencies so crates such as mcpref-testkit publish first.
topo_order() {
    local manifest="$1"
    shift
    cargo metadata --manifest-path "$manifest" --no-deps --format-version 1 |
        node -e '
const data = JSON.parse(require("node:fs").readFileSync(0, "utf8"));
const selected = new Set(process.argv.slice(1));
const ws = new Set(data.workspace_members);
const pkgs = new Map();
for (const p of data.packages) {
  if (ws.has(p.id) && selected.has(p.name)) pkgs.set(p.name, p);
}
const deps = new Map();
const rdeps = new Map();
for (const name of pkgs.keys()) { deps.set(name, new Set()); rdeps.set(name, new Set()); }
for (const [name, p] of pkgs) {
  for (const d of p.dependencies) {
    if (d.name !== name && pkgs.has(d.name)) {
      deps.get(name).add(d.name);
      rdeps.get(d.name).add(name);
    }
  }
}
const ready = [...pkgs.keys()].filter((n) => deps.get(n).size === 0).sort();
const order = [];
while (ready.length > 0) {
  const cur = ready.shift();
  order.push(cur);
  for (const next of [...rdeps.get(cur)].sort()) {
    const s = deps.get(next);
    s.delete(cur);
    if (s.size === 0) { ready.push(next); ready.sort(); }
  }
}
if (order.length !== pkgs.size) {
  console.error("publish-crates: dependency cycle detected among selected crates");
  process.exit(1);
}
process.stdout.write(order.join("\n") + (order.length ? "\n" : ""));
' "$@"
}

# Parse crates.io "Please try again after <timestamp>" and print "<seconds> <local_wake_time>".
compute_retry_wait() {
    local log_file="$1"
    local fallback="$2"
    node -e '
const fs = require("node:fs");
const text = fs.readFileSync(process.argv[1], "utf8");
const fallback = Number(process.argv[2]);
const buffer = 10;
let wait = fallback;
const m = text.match(/Please try again after ([^\r\n]+)/i);
if (m) {
  const raw = m[1].replace(/\s+or\s+email.*$/i, "").replace(/\.\s*$/, "").trim();
  const until = Date.parse(raw);
  if (Number.isFinite(until)) {
    const diff = Math.ceil((until - Date.now()) / 1000) + buffer;
    if (diff > 0) wait = diff;
  }
}
const wake = new Date(Date.now() + wait * 1000).toLocaleTimeString([], {
  hour: "2-digit",
  minute: "2-digit",
  second: "2-digit",
  timeZoneName: "short",
});
console.log(wait + " " + wake);
' "$log_file" "$fallback"
}

is_rate_limit_error() {
    grep -Eiq '(429 Too Many Requests|status 429|too many (new )?crates|Please try again after|rate[ -]?limit)' "$1"
}

is_already_uploaded_error() {
    grep -Eiq '(already uploaded|already exists)' "$1"
}

dry_run=0
allow_dirty=0
no_verify=0
assume_yes=0
registry=""
retry_delay=610
crate_delay=5
max_retries=10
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
        --retry-delay)
            if [ "$#" -lt 2 ] || ! is_nonneg_int "$2"; then
                printf 'publish-crates: --retry-delay requires a non-negative integer\n' >&2
                exit 2
            fi
            retry_delay="$2"
            shift
            ;;
        --crate-delay)
            if [ "$#" -lt 2 ] || ! is_nonneg_int "$2"; then
                printf 'publish-crates: --crate-delay requires a non-negative integer\n' >&2
                exit 2
            fi
            crate_delay="$2"
            shift
            ;;
        --max-retries)
            if [ "$#" -lt 2 ] || ! is_nonneg_int "$2"; then
                printf 'publish-crates: --max-retries requires a non-negative integer\n' >&2
                exit 2
            fi
            max_retries="$2"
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
require_cmd node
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
candidates=()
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
    candidates+=("$crate")
done

if [ "${#skipped[@]}" -gt 0 ]; then
    printf 'Skipped %d already-published crate(s) at %s: %s\n' \
        "${#skipped[@]}" "$version" "${skipped[*]}"
fi

if [ "${#candidates[@]}" -eq 0 ]; then
    printf 'ok: all selected crates are already published at version %s\n' "$version"
    exit 0
fi

to_publish=()
while IFS= read -r crate; do
    [ -n "$crate" ] && to_publish+=("$crate")
done < <(topo_order "$work/Cargo.toml" "${candidates[@]}")

action="publish"
if [ "$dry_run" -eq 1 ]; then
    action="dry-run"
fi
target_label="${registry:-crates.io}"

printf 'Ready to %s %d crate(s) at version %s to %s (in dependency order):\n' \
    "$action" "${#to_publish[@]}" "$version" "$target_label"
printf '  %s\n' "${to_publish[@]}"

if [ "$dry_run" -eq 1 ]; then
    cmd=(cargo publish --manifest-path "$work/Cargo.toml" --workspace --allow-dirty --dry-run --target-dir "$target_dir")
    for crate in "${excludes[@]}"; do
        cmd+=(--exclude "$crate")
    done
    if [ "$no_verify" -eq 1 ]; then
        cmd+=(--no-verify)
    fi
    if [ -n "$registry" ]; then
        cmd+=(--registry "$registry")
    fi
    if ! "${cmd[@]}"; then
        exit 5
    fi
    exit 0
fi

if [ "$assume_yes" -eq 0 ]; then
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

total="${#to_publish[@]}"
idx=0
log_file="$work/publish.log"

for crate in "${to_publish[@]}"; do
    idx=$((idx + 1))
    attempt=0
    while true; do
        if [ "$attempt" -gt 0 ] && [ -z "$registry" ] && is_published_on_crates_io "$crate" "$version" "$index_body"; then
            printf '[%d/%d] Skipping %s %s (now in crates.io index)\n' "$idx" "$total" "$crate" "$version"
            break
        fi

        printf '[%d/%d] Publishing %s %s...\n' "$idx" "$total" "$crate" "$version"
        cmd=(cargo publish --manifest-path "$work/Cargo.toml" -p "$crate" --allow-dirty --target-dir "$target_dir")
        if [ "$no_verify" -eq 1 ]; then
            cmd+=(--no-verify)
        fi
        if [ -n "$registry" ]; then
            cmd+=(--registry "$registry")
        fi

        set +e
        "${cmd[@]}" 2>&1 | tee "$log_file"
        status="${PIPESTATUS[0]}"
        set -e

        if [ "$status" -eq 0 ]; then
            printf '[%d/%d] Published %s %s\n' "$idx" "$total" "$crate" "$version"
            if [ "$idx" -lt "$total" ] && [ "$crate_delay" -gt 0 ]; then
                sleep "$crate_delay"
            fi
            break
        fi

        if is_already_uploaded_error "$log_file"; then
            printf '[%d/%d] Skipping %s %s (already on %s)\n' "$idx" "$total" "$crate" "$version" "$target_label"
            break
        fi

        if is_rate_limit_error "$log_file"; then
            attempt=$((attempt + 1))
            if [ "$max_retries" -gt 0 ] && [ "$attempt" -gt "$max_retries" ]; then
                printf 'publish-crates: exceeded %d rate-limit retries for %s\n' "$max_retries" "$crate" >&2
                exit 5
            fi
            IFS=' ' read -r wait_secs wake_time < <(compute_retry_wait "$log_file" "$retry_delay")
            printf '[%d/%d] Rate limited by %s on %s; sleeping %ss (until %s) before retry %d...\n' \
                "$idx" "$total" "$target_label" "$crate" "$wait_secs" "$wake_time" "$attempt" >&2
            sleep "$wait_secs"
            continue
        fi

        printf 'publish-crates: failed to publish %s (exit %d); stopping\n' "$crate" "$status" >&2
        exit 5
    done
done

printf 'ok: published %d crate(s) at version %s to %s\n' "$total" "$version" "$target_label"
