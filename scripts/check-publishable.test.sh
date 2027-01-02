#!/usr/bin/env bash
# Tests scripts/check-publishable.sh with invented crates and a local HTTP index.
# Leaves out: live network queries to index.crates.io.
#
# usage: scripts/check-publishable.test.sh
# exit:  0 every case passed, 1 a case failed, 4 missing tool
set -euo pipefail

command -v node >/dev/null || {
    printf 'check-publishable.test: node is required\n' >&2
    exit 4
}

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d)"
server=""
finish() {
    if [ -n "$server" ]; then
        kill "$server" 2>/dev/null || true
        wait "$server" 2>/dev/null || true
    fi
    rm -rf "$work"
}
trap finish EXIT

# On the fake crates.io index: `abc`, `there`, and `user`.
mkdir -p "$work/index/3/a" "$work/index/th/er" "$work/index/us/er"
touch "$work/index/3/a/abc" "$work/index/th/er/there" "$work/index/us/er/user"

: >"$work/port"
node -e '
const http = require("node:http");
const fs = require("node:fs");
const path = require("node:path");
const root = process.argv[1];
const portFile = process.argv[2];
const srv = http.createServer((req, res) => {
  const rel = (req.url || "/").replace(/^\/+/, "");
  const file = path.join(root, rel);
  if (file.startsWith(root + path.sep) && fs.existsSync(file) && fs.statSync(file).isFile()) {
    res.writeHead(200);
    res.end("{}");
  } else {
    res.writeHead(404);
    res.end();
  }
});
srv.listen(0, "127.0.0.1", () => {
  fs.writeFileSync(portFile, String(srv.address().port));
});
' "$work/index" "$work/port" &
server=$!

port=""
for _ in $(seq 1 100); do
    if [ -s "$work/port" ]; then
        port="$(<"$work/port")"
        break
    fi
    sleep 0.1
done
[ -n "$port" ] || {
    printf 'check-publishable.test: the local index did not start\n' >&2
    exit 1
}

# crate NAME PUBLISH DEPENDENCIES, as `cargo metadata` writes it
crate() { printf '{"name":"%s","publish":%s,"dependencies":[%s]}' "$1" "$2" "$3"; }
# on NAME KIND REQUIREMENT OPTIONAL: a dependency on a crate of the workspace
on() { printf '{"name":"%s","path":"/x","kind":%s,"req":"%s","optional":%s}' "$1" "$2" "$3" "$4"; }

failed=0
# expect CODE TEXT INDEX ARGUMENTS CRATE...: empty TEXT means no :: annotation may appear
expect() {
    local code="$1" text="$2" index="$3" arguments="$4" said got=0
    shift 4
    (
        IFS=,
        printf '{"packages":[%s]}' "$*"
    ) >"$work/metadata"
    # $arguments is empty or one flag.
    # shellcheck disable=SC2086
    said="$(CRATES_INDEX="$index" CARGO_METADATA="$work/metadata" CRATES_RETRIES=0 \
        NO_PROXY=127.0.0.1 no_proxy=127.0.0.1 \
        bash "$here/check-publishable.sh" $arguments 2>&1)" || got=$?
    if [ "$got" -ne "$code" ] || [[ "$said" != *"$text"* ]] ||
        { [ -z "$text" ] && [[ "$said" == *::* ]]; }; then
        printf 'FAILED: expected %s and %q, got %s: %s\n' "$code" "$text" "$got" "$said" >&2
        failed=1
    fi
}

up="http://127.0.0.1:${port}"
there="$(crate there null "")"
kept="$(crate kept '[]' "")"

expect 0 "" "$up" "" "$there" "$(crate abc null "$(on there null '^1' false)")"
expect 0 '["abc","there"]' "$up" "--list" "$there" "$(crate abc null "")" "$kept"
# A crate that is not published may be missing and may depend on what it likes.
expect 0 "" "$up" "" "$there" "$(crate gone '[]' "$(on kept null '^1' false)")" "$kept"

expect 1 "::error::user depends on kept" "$up" "" "$kept" "$(crate user null "$(on kept null '^1' false)")"
expect 1 "::error::user depends on kept" "$up" "" "$kept" "$(crate user null "$(on kept null '^1' true)")"
expect 1 "::error::user depends on kept" "$up" "" "$kept" "$(crate user null "$(on kept '"dev"' '^1' false)")"
expect 0 "" "$up" "" "$kept" "$(crate user null "$(on kept '"dev"' '*' false)")"

expect 1 "::error::missing is not on crates.io" "$up" "" "$there" "$(crate missing null "")"
expect 0 "::warning::missing is not on crates.io" "$up" "--report" "$there" "$(crate missing null "")"

# Nothing listens on port 1.
expect 1 "::error::cannot tell if there is on crates.io" "http://127.0.0.1:1" "" "$there"
expect 1 "no crate of the workspace is publishable" "$up" "" "$kept"
expect 0 '[]' "$up" "--list" "$kept"
expect 2 "usage:" "$up" "--other" "$there"

[ "$failed" -eq 0 ] || exit 1
printf 'check-publishable.sh: every case is as expected\n'
