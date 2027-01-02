#!/usr/bin/env bash
# Generates projects from this template and runs each one's own checks:
#   smallest   only standard input and output
#   small      with tools and tasks; then adds a tool, which has to pass all three levels and answer from a container
#   web-only   over HTTP alone, with skills and other files
#   by-auth    authorization, which turns HTTP on, pages without tasks, a server card, and events
#   everything all features, with a description full of marks that mean something to a shell or to Rust; it
#              also serves an OCI layout that is made here
# Also checks that an answer that cannot be used is refused, and that generated projects hold no copied
# `crates/mcpref-*` folders and depend on the published `mcpref-*` crates from crates.io (ADR-018).
#
# usage: scripts/check-template.sh
# exit:  0 ok, 1 a check failed
set -euo pipefail
cd "$(dirname "$0")/.."

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
# Generate from the files that Git knows, not from build output.
mkdir "$work/template"
git ls-files -z --cached --others --exclude-standard |
    while IFS= read -r -d '' file; do [ ! -e "$file" ] || printf '%s\0' "$file"; done |
    tar --null -T - -cf - | tar -xf - -C "$work/template"
builds="$(scripts/build-folder.sh)/check-template"
# What `just gate` runs in a project, apart from each feature set: `coverage` runs the tests of `check`, and
# `doc-test` its examples, so that nothing is built twice. `my-small` runs all three levels as they are.
own='fmt-check lint scripts-lint docs-lint coverage doc-test msrv deny doc-build'

fail() {
    echo "check-template: $1" >&2
    exit 1
}

generate() {
    cargo generate --path "$work/template" --destination "$work" --silent --allow-commands \
        --name "$1" -d "description=$2" -d "namespace=$3" -d "features=$4" >"$work/log" 2>&1
}
refuse() {
    local want="$1"
    shift
    if generate "$@"; then fail "it made a project from: $*"; fi
    grep -qF -- "$want" "$work/log" || fail "expected '$want' for: $*, and got: $(cat "$work/log")"
    # cargo-generate makes the folder before it asks the hook, and leaves it empty.
    if [ -d "$work/$1" ]; then rmdir "$work/$1" || fail "it left files behind for: $*"; fi
}

# Prints each crate of the template that depends on a crate of the project, also for its tests only.
project_needed() {
    # shellcheck disable=SC2016 # The text is a program for Node, and not for the shell.
    cargo metadata --locked --format-version 1 --no-deps | node -e '
        const { packages } = JSON.parse(require("node:fs").readFileSync(0, "utf8"));
        const isOwn = (name) => !name.startsWith("mcpref-") || /^mcpref-custom(-events)?$/.test(name);
        for (const crate of packages.filter((one) => !isOwn(one.name))) {
            for (const needed of crate.dependencies.filter((one) => isOwn(one.name) && one.source === null)) console.log(`${crate.name} depends on ${needed.name}`);
        }'
}

cargo run --quiet -- --help >/dev/null || fail "'cargo run' does not start the server of the template itself"
needed="$(project_needed)" || fail "Cargo could not list the crates of the template"
[ -z "$needed" ] || fail "a crate of the template depends on a crate of the project: $needed"

# Every feature is offered, and nothing else is. `content` and `https` come with the features that need them.
known="$(sed -n '/^\[features\]/,/^$/s/^\([a-z-]*\) = .*/\1/p' crates/mcpref-server/Cargo.toml | grep -vxE 'default|content|https' | sort | xargs)"
offered="$(sed -n 's/^choices = \[\(.*\)\]/\1/p' cargo-generate.toml | tr -d '" ' | tr ',' '\n' | sort | xargs)"
[ "$known" = "$offered" ] || fail "cargo-generate.toml offers '$offered', and the features are '$known'"

refuse "cannot be used for Rust crates" "a-$(printf 'x%.0s' $(seq 1 40))" "A server" com.example stdio
refuse "name of a library" serde "A server" com.example stdio
refuse "as the crates of the template do" mcpref-core "A server" com.example stdio
refuse "no transport was chosen" weather "A server" com.example tools
refuse "" weather "$(printf 'x%.0s' $(seq 1 101))" com.example stdio
refuse "" weather "" com.example stdio
refuse "" weather "A server" "not a domain" stdio
refuse "invisible character" weather "$(printf 'left \342\200\256 right')" com.example stdio

# The names that the template's crates hold, with `_` for each `-`. A project keeps these in Cargo.toml and
# `use` statements because those crates come from crates.io under their published names.
template_crates="$(cd "$work/template/crates" && printf '%s\n' mcpref-* | grep -vxE 'mcpref-(custom|custom-events|conformance)')"

# If the template's version is not yet on crates.io (for example on a release PR before tagging/publishing,
# or when MCPREF_CHECK_LOCAL=1 is set), patch crates.io in `$work/.cargo/config.toml` (outside every
# generated project) so generation and checks test the local commit's crates without copying them into projects.
version="$(scripts/manifest-version.sh)"
using_local_patch=0
if [ "${MCPREF_CHECK_LOCAL:-0}" = "1" ]; then
    using_local_patch=1
else
    index_body="$work/mcpref-server.jsonl"
    code="$(curl -sS -A "modelcontextprotocol-reference-check-template/1.0" --max-time 15 \
        -o "$index_body" -w '%{http_code}' "https://index.crates.io/mc/pr/mcpref-server" || printf '000')"
    if [ "$code" != "200" ] || ! jq -s -e --arg v "$version" 'any(.[]; .vers == $v)' "$index_body" >/dev/null 2>&1; then
        using_local_patch=1
    fi
fi
if [ "$using_local_patch" -eq 1 ]; then
    mkdir -p "$work/.cargo" "$work/tmp"
    {
        printf '[patch.crates-io]\n'
        while IFS= read -r crate; do
            [ -n "$crate" ] || continue
            printf '%s = { path = "%s/template/crates/%s" }\n' "$crate" "$work" "$crate"
        done <<<"$template_crates"
    } >"$work/.cargo/config.toml"
    # cargo-generate runs template/setup.mjs in a temp folder under TMPDIR; putting TMPDIR under $work
    # lets that hook inherit $work/.cargo/config.toml during `cargo update --workspace`.
    export TMPDIR="$work/tmp"
    echo "note: version $version is not on crates.io yet; patching mcpref-* locally via $work/.cargo/config.toml"
fi

# Each feature has to give a project with either transport alone, and pages without a mistake in them.
for transport in stdio http; do
    for feature in $offered; do
        name="one-$transport-$feature"
        generate "$name" "A server" com.example "$transport,$feature" || fail "$transport with $feature: $(cat "$work/log")"
        (cd "$work/$name" && npx --yes markdownlint-cli2@0.25.0 '**/*.md') >"$work/log" 2>&1 || fail "$transport with $feature: $(cat "$work/log")"
        rm -rf "${work:?}/$name"
    done
done
echo "ok: each feature gives a project with stdio alone and with http alone"

{
    echo "$template_crates"
    for crate in $template_crates; do
        grep -rhoE 'mcpref([-_][a-z0-9]+)+' "$work/template/crates/$crate" || true
    done
} | tr - _ | grep -vE '^mcpref_custom' | sort -u >"$work/fixed"

# Searches a project where the template's name may not stay: everywhere but in the page that lists where that
# name stays.
search() {
    git grep "$@" -- ':!docs/reference/template-names.md' || true
}
# Lines in Cargo.lock may name transitive mcpref-* crates resolved from crates.io.
listed="^Cargo\\.lock:[0-9]+:.*($(printf '%s' "$template_crates" | tr '\n' '|'))([^a-z0-9-]|\$)"

# Runs a project's own checks, and verifies that no copied template crates or stale names remain.
check() {
    local name="$1"
    shift
    cd "$work/$name"
    # A folder for each, because a coverage report counts every program that it finds.
    export CARGO_TARGET_DIR="$builds/$name"
    rm -rf "$CARGO_TARGET_DIR/llvm-cov-target"
    [ -d .git ] || git init -q
    git add -A
    # No copied template crate folder, no template.toml, and no path dependency on mcpref-*.
    if find crates -maxdepth 1 -type d -name 'mcpref-*' | grep -q .; then
        fail "$name still contains copied crates/mcpref-* folders"
    fi
    [ ! -e template.toml ] || fail "$name still has template.toml"
    [ ! -e scripts/check-template-crates.mjs ] || fail "$name still has scripts/check-template-crates.mjs"
    [ ! -e scripts/update-template.mjs ] || fail "$name still has scripts/update-template.mjs"
    if grep -qE '^path = "crates/mcpref-' Cargo.toml; then
        fail "$name still has a path dependency on a template crate in Cargo.toml"
    fi
    # A name may go on after a fixed one, as the metric `mcpref_requests_total` does after `mcpref_requests`.
    left="$(search -hoIiE 'mcpref([-_][a-z0-9]+)*' | tr - _ | sort -u | awk -v list="$work/fixed" '
        BEGIN { while ((getline line < list) > 0) fixed[line] = 1 }
        { for (name = $0; name != "" && !(name in fixed); sub(/_?[^_]*$/, "", name)) continue; if (name == "") print }' | xargs)"
    [ -z "$left" ] || fail "$name still has the name of the template: $left"
    if git grep -nI 'modelcontextprotocol-reference' -- ':!README.md'; then fail "$name still points to the template"; fi
    if git grep -nIE '^(id|relationships):' -- docs; then fail "$name repeats an id of the template's documents"; fi
    if git grep -nIE "^[[:space:]]*(#|//|<!--) (only|end): (template|content|https|${known// /|})( -->)?\$"; then fail "$name still has a mark"; fi
    for gone in "$@"; do
        if search -nIE "$gone" | grep -vE "$listed"; then fail "$name still refers to $gone"; fi
    done
    # Cargo is not to change the lock file: the image is built with it as it is.
    cargo metadata --locked --format-version 1 >/dev/null
    # shellcheck disable=SC2086 # Each recipe is an argument of its own.
    just $own 2>&1 | tee "$work/check-$name.log"
    cd - >/dev/null
}

# The template crates that Cargo resolves and builds for a project.
built() {
    (cd "$work/$1" && cargo tree --locked --workspace --all-features -e normal,build,dev --prefix none --format '{p}') |
        cut -d' ' -f1 | grep '^mcpref-' | sort -u | xargs
}

generate my-smallest "A server" com.example stdio || fail "$(cat "$work/log")"
check my-smallest '(mcpref|my[-_]smallest)[-_](https?|auth|tools|custom(-events)?|example|testkit|content(-oci(-fetch)?)?|resources|prompts|skills|completion|input|tasks|apps|subscriptions|events|server-card|telemetry)' \
    'feature = "(https?|auth|tools|example|content(-oci(-fetch)?)?|resources|prompts|skills|completion|input|tasks|apps|subscriptions|events(-webhook)?|server-card|telemetry)"' 'mount-content|content\.Dockerfile|ask-the-user|run-long-work|show-a-page|publish-a-card|publish-events|send-events|report-changes|serve-over-http|check-callers|let-programs-in|let-a-company|test-issuer|watch-the-server'
# Cargo resolves only the crates needed by `stdio`.
smallest="$(built my-smallest)" || exit 1
[ "$smallest" = "mcpref-core mcpref-server mcpref-stdio" ] || fail "my-smallest builds: $smallest"

generate my-small "A server" org.example.tools-team stdio,http,tools,tasks || fail "$(cat "$work/log")"
check my-small '(mcpref|my[-_]small)[-_](https|auth|example|content(-oci(-fetch)?)?|resources|prompts|skills|completion|input|apps|subscriptions|events|server-card|telemetry)' 'feature = "(https|auth|example|content(-oci(-fetch)?)?|resources|prompts|skills|completion|input|apps|subscriptions|events(-webhook)?|server-card|telemetry)"' 'publish-a-card|publish-events|send-events|check-callers|let-programs-in|let-a-company|test-issuer|watch-the-server'
(
    cd "$work/my-small"
    # A feature of the template is not made a second time: neither one that is on, nor one that was left out.
    for taken in http example custom custom-events; do
        if just new feature "$taken" >"$work/log" 2>&1; then fail "'just new feature $taken' made a second $taken"; fi
        grep -qE "'$taken' is taken by a crate or a feature of the server|crates/my-small-$taken exists already" "$work/log" || fail "'just new feature $taken' gave: $(cat "$work/log")"
        [ -z "$(git status --porcelain | grep -v '^A ' || true)" ] || fail "'just new feature $taken' changed a file"
    done
    # The developer may change the name that clients see. What is added later still gets the project's name.
    sed -i.bak 's/^const NAME: &str = "my-small";$/const NAME: \&str = "small-tools";/' crates/my-small/src/lib.rs
    rm crates/my-small/src/lib.rs.bak
    grep -q '^const NAME: &str = "small-tools";$' crates/my-small/src/lib.rs || fail "the name of my-small is not where it was"
    just new tool say_hello
    [ -f crates/my-small-custom/src/say_hello.rs ] || fail "the new tool is not in the project's own crate"
    # The code in the tutorial has to pass the checks too.
    just new tool plan_walk
    # shellcheck disable=SC2016 # The marks around the code are not commands.
    sed -n '/^```rust$/,/^```$/p' "$work/template/docs/tutorials/first-server.md" | sed -e '/^```/d' -e 's/trails/my_small/g' >crates/my-small-custom/src/plan_walk.rs
    just fmt
    git add -A
    # A tool of the project that breaks a rule of the safety kit stops the project's own checks.
    just new tool unsafe_tool
    sed -i.bak '/The text to give back/d' crates/my-small-custom/src/unsafe_tool.rs
    rm crates/my-small-custom/src/unsafe_tool.rs.bak
    if cargo test --locked -p my-small --test safety >"$work/log" 2>&1; then fail "my-small passed its safety test with a tool that breaks a rule"; fi
    grep -qF "my_small_unsafe_tool: its argument 'text' has no description" "$work/log" || fail "the safety test of my-small gave: $(tail -20 "$work/log")"
    rm crates/my-small-custom/src/unsafe_tool.rs
    git checkout -- crates/my-small-custom/src/lib.rs
    [ -z "$(git status --porcelain | grep -v '^A ' || true)" ] || fail "the unsafe tool of my-small is not gone"
    # `release` runs `gate`, which runs `check`.
    if [ "$using_local_patch" -eq 1 ]; then
        just gate
        just features
        echo "note: skipping container check in my-small while version $version is patched locally"
    else
        just release
        image="check-template-$$"
        docker build --quiet --tag "$image" . >/dev/null
        trap 'docker image rm -f "$image" >/dev/null' EXIT
        meta='"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"check","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}}'
        call='"name":"my_small_say_hello","arguments":{"text":"hello from the container"}'
        answer="$(printf '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{%s,%s}}\n' "$call" "$meta" |
            docker run --rm --interactive --read-only --cap-drop ALL --network none "$image" 2>/dev/null)"
        case "$answer" in
            *'"text":"hello from the container"'*'"isError":false'*) echo "ok: a new tool answered from a container" ;;
            *) fail "the new tool answered: $answer" ;;
        esac
    fi
)

# No page or script may count on the transport that was not chosen.
generate web-only "A server" com.example http,skills,prompts || fail "$(cat "$work/log")"
check web-only '(mcpref|web[-_]only)[-_]stdio' '(web-only|--) stdio' 'FEATURES=[a-z,]*(stdio|tools)'
if [ "$using_local_patch" -eq 1 ]; then
    echo "note: skipping container check in web-only while version $version is patched locally"
else
    (cd "$work/web-only" && just container)
fi
grep -q -- '--tag web-only-content ' "$work/web-only/content.Dockerfile" || fail "web-only names the image of its content: $(grep -e --tag "$work/web-only/content.Dockerfile")"

# The first feature turns a transport on, so no other is needed.
generate by-auth "A server" org.example.tools-team auth,apps,server-card,events || fail "$(cat "$work/log")"
check by-auth 'events[-_]webhook' 'send-events'
# A new feature crate is added to the project's workspace and checked automatically by `--workspace`.
(
    cd "$work/by-auth"
    just new feature odd-jobs
    [ -d crates/by-auth-odd-jobs ] || fail "by-auth did not create crates/by-auth-odd-jobs"
    grep -qF '"crates/by-auth-odd-jobs"' Cargo.toml || fail "by-auth did not add crates/by-auth-odd-jobs to Cargo.toml"
    git add -A
    # shellcheck disable=SC2086
    just $own
)

# None of this may run, and all of it has to come back as it was.
# shellcheck disable=SC2016
words='It'"'"'s "quick" \ `id` $(touch pwned) ${HOME} {name} %s <b> *x* #1 é 🦀; touch pwned & | end'
generate everything-server "$words" com.example "${offered// /,}" || fail "$(cat "$work/log")"
check everything-server
[ -z "$(find "$work" -name pwned)" ] || fail "a part of the description ran as a command"
cd "$work/everything-server"
shown="$(cargo run --quiet -- --help | head -1)"
[ "$shown" = "$words" ] || fail "the description became: $shown"
# The files of the tutorial about content have to be served as it says, by the client that it shows.
mkdir "$work/tutorial"
node - "$work/template/docs/tutorials/first-content-image.md" "$work/tutorial" <<'END'
const { mkdirSync, readFileSync, writeFileSync } = require('node:fs');
const { dirname, join } = require('node:path');
const [page, folder] = process.argv.slice(2);
for (const [, path, text] of readFileSync(page, 'utf8').matchAll(/(?:Create|Replace\s+everything\s+in)\s+`([^`]+)`[^`]*:\n\n```\w+\n(.*?)^```$/gms)) {
  mkdirSync(dirname(join(folder, path)), { recursive: true });
  writeFileSync(join(folder, path), text);
}
END
ask() {
    (cd "$work/tutorial" && node ask.mjs "$@" cargo run --quiet --manifest-path "$work/everything-server/Cargo.toml" -- stdio --content content)
}
case "$(ask resources/read content:///shop/opening-hours.md)" in *"Saturday: 7:00 to 13:00"*) ;; *) fail "the resource of the tutorial is not served" ;; esac
case "$(ask skills/list -)" in *skill://plan-order/references/times.md*) ;; *) fail "the skill of the tutorial is not served" ;; esac
# The same files as an OCI layout, which the project reads itself: one blob for each file, with its path as the
# title. The project has to serve them under the domain of the mount, and to refuse the layout under another digest.
digest="$(
    node - "$work/tutorial/content" "$work/layout" <<'END'
const { createHash } = require('node:crypto');
const { mkdirSync, readdirSync, readFileSync, writeFileSync } = require('node:fs');
const { join } = require('node:path');
const [content, layout] = process.argv.slice(2);
mkdirSync(join(layout, 'blobs/sha256'), { recursive: true });
const store = (bytes) => {
  const hex = createHash('sha256').update(bytes).digest('hex');
  writeFileSync(join(layout, 'blobs/sha256', hex), bytes);
  return { digest: `sha256:${hex}`, size: bytes.length };
};
const layers = readdirSync(content, { recursive: true, withFileTypes: true }).filter((entry) => entry.isFile()).map((entry) => {
  const path = join(entry.parentPath, entry.name);
  const title = path.slice(content.length + 1).replaceAll('\\', '/');
  return { mediaType: 'application/octet-stream', ...store(readFileSync(path)), annotations: { 'org.opencontainers.image.title': title } };
});
const manifest = store(Buffer.from(JSON.stringify({
  schemaVersion: 2,
  mediaType: 'application/vnd.oci.image.manifest.v1+json',
  artifactType: 'application/vnd.example.content.v1',
  config: { mediaType: 'application/vnd.oci.empty.v1+json', ...store(Buffer.from('{}')) },
  layers,
})));
writeFileSync(join(layout, 'oci-layout'), '{"imageLayoutVersion":"1.0.0"}');
writeFileSync(join(layout, 'index.json'), JSON.stringify({ schemaVersion: 2, manifests: [{ mediaType: 'application/vnd.oci.image.manifest.v1+json', ...manifest }] }));
console.log(manifest.digest);
END
)"
ask_mount() {
    local source="$1"
    shift
    (cd "$work/tutorial" && node ask.mjs "$@" cargo run --quiet --manifest-path "$work/everything-server/Cargo.toml" -- stdio --mount "type=oci,source=$source,domain=handbook")
}
case "$(ask_mount "$work/layout@$digest" resources/read content:///handbook/shop/opening-hours.md)" in *"Saturday: 7:00 to 13:00"*) ;; *) fail "the resource of the layout is not served under its domain" ;; esac
case "$(ask_mount "$work/layout@$digest" skills/list -)" in *skill://handbook/plan-order/references/times.md*) ;; *) fail "the skill of the layout is not served under its domain" ;; esac
other="sha256:$(printf 'another artifact' | shasum -a 256 | cut -d' ' -f1)"
if ask_mount "$work/layout@$other" resources/read content:///handbook/shop/opening-hours.md >"$work/log" 2>&1; then fail "the project served a layout under a digest that is not its own"; fi
grep -qF '#artifact-invalid"' "$work/log" || fail "a layout under another digest did not give the error artifact-invalid: $(cat "$work/log")"
grep -qF "the layout has no manifest with the digest '$other'" "$work/log" || fail "a layout under another digest gave another reason: $(cat "$work/log")"
echo "ok: the project serves an OCI layout under the domain of its mount"
echo "ok: five projects were generated and passed their own checks"
