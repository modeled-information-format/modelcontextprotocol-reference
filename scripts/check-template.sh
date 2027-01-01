#!/usr/bin/env bash
# Generates projects from this template and runs each one's own checks:
#   smallest   only standard input and output
#   small      with tools and tasks; then adds a tool, which has to pass all three levels and answer from a container
#   web-only   over HTTP alone, with skills and other files
#   by-auth    authorization, which turns HTTP on, pages without tasks, a server card, and events
#   everything all features, with a description full of marks that mean something to a shell or to Rust; it
#              also serves an OCI layout that is made here
# Also checks that an answer that cannot be used is refused.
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

# Prints each crate of the template that depends on a crate of the project, also for its tests only. The project's
# crates are the two for its own tools and events, and each one whose name does not start like `mcpref-core`.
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

# The names that the template's crates hold, with `_` for each `-`. A project keeps these, and no other name
# of the template. The program's crate and the two crates for the developer's own code hold the project's name.
template_crates="$(cd "$work/template/crates" && printf '%s\n' mcpref-* | grep -vxE 'mcpref-(custom|custom-events|conformance)')"
{
    echo "$template_crates"
    for crate in $template_crates; do
        grep -rhoE 'mcpref([-_][a-z0-9]+)+' "$work/template/crates/$crate" || true
    done
} | tr - _ | grep -vE '^mcpref_custom' | sort -u >"$work/fixed"

# Searches a project where the template's name may not stay: everywhere but in the template's crates, and in the
# page that lists where that name stays. The page names every crate of the template, chosen or not.
search() {
    git grep "$@" -- ':!crates/mcpref-*' ':!docs/reference/template-names.md' || true
}
# The lines of the workspace, of the lock file, and of the record that name a crate of the template. Every such crate stays in
# a project, so these lines do not refer to a thing that was removed. No other line is left out.
listed="^(Cargo\\.(toml|lock)|template\\.toml):[0-9]+:.*($(printf '%s' "$template_crates" | tr '\n' '|'))([^a-z0-9-]|\$)"

# Runs a project's own checks, and looks for names that should be gone.
check() {
    local name="$1"
    shift
    cd "$work/$name"
    # A folder for each, because a coverage report counts every program that it finds.
    export CARGO_TARGET_DIR="$builds/$name"
    # The folder outlives a run, and the project is at a new path each time. A coverage report counts every test
    # program there whose name is one of the project's, also one of an older run, whose lines then count as not run.
    rm -rf "$CARGO_TARGET_DIR/llvm-cov-target"
    [ -d .git ] || git init -q
    git add -A
    # Each crate of the template is here under its own name, and each of its files is the template's.
    for crate in $template_crates; do
        [ -d "crates/$crate" ] || fail "$name lacks the crate $crate of the template"
        diff -r "$work/template/crates/$crate" "crates/$crate" >"$work/log" || fail "$name changed the crate $crate: $(cat "$work/log")"
    done
    # A name may go on after a fixed one, as the metric `mcpref_requests_total` does after `mcpref_requests`.
    left="$(search -hoIiE 'mcpref([-_][a-z0-9]+)*' | tr - _ | sort -u | awk -v list="$work/fixed" '
        BEGIN { while ((getline line < list) > 0) fixed[line] = 1 }
        { for (name = $0; name != "" && !(name in fixed); sub(/_?[^_]*$/, "", name)) continue; if (name == "") print }' | xargs)"
    [ -z "$left" ] || fail "$name still has the name of the template: $left"
    if git grep -nI 'modelcontextprotocol-reference' -- ':!README.md'; then fail "$name still points to the template"; fi
    if git grep -nIE '^(id|relationships):' -- docs; then fail "$name repeats an id of the template's documents"; fi
    # The crates of the template keep their marks, as comments. No other file may have one. A mark is a whole
    # line of comment, as `template/setup.mjs` reads it: an error that says "serves only: prompts" is none.
    if git grep -nIE "^[[:space:]]*(#|//|<!--) (only|end): (template|content|https|${known// /|})( -->)?\$" -- ':!crates/mcpref-*'; then fail "$name still has a mark"; fi
    for gone in "$@"; do
        if search -nIE "$gone" | grep -vE "$listed"; then fail "$name still refers to $gone"; fi
    done
    # Cargo is not to change the lock file: the image is built with it as it is.
    cargo metadata --locked --format-version 1 >/dev/null
    needed="$(project_needed)" || fail "Cargo could not list the crates of $name"
    [ -z "$needed" ] || fail "in $name, a crate of the template depends on a crate of the project: $needed"
    # shellcheck disable=SC2086 # Each recipe is an argument of its own.
    just $own 2>&1 | tee "$work/check-$name.log"
    cd - >/dev/null
}

# The crates of the template that a project compiled, lints, tests, or would build for its checks. The build
# folder outlives a run, and Cargo prints no line for a crate that it built before. So the log names the crates
# only on the first run. On every run, Cargo lists each crate that the lint uses, built now or before.
built() {
    local packages lint
    packages="$(sed -n 's/^    cargo test \(.*\) --all-features --lib --bins --tests$/\1/p' "$work/$1/justfile")"
    lint="$(sed -n 's/^    cargo clippy \(.*\) -- -D warnings$/\1/p' "$work/$1/justfile")"
    [ -n "$packages" ] && [ -n "$lint" ] || fail "$1 has no test or no lint in its justfile"
    # Before the list is made, so that a stop here stops the run: the list below is made in a shell of its own.
    # shellcheck disable=SC2086 # Each `-p NAME` is an argument of its own.
    (cd "$work/$1" && CARGO_TARGET_DIR="$builds/$1" cargo clippy --locked $lint --message-format=json -- -D warnings 2>"$work/log") |
        grep -oE '"package_id":"path\+file://[^"#]*/crates/[^"#/]+#' | sed -E 's|.*/crates/([^#]+)#|\1|' >"$work/lint" || true
    [ -s "$work/lint" ] || fail "Cargo listed no crate for the lint of $1: $(cat "$work/log")"
    {
        # shellcheck disable=SC2086
        (cd "$work/$1" && cargo tree --locked $packages --all-features -e normal,build,dev --prefix none --format '{p}') | cut -d' ' -f1
        sed -nE 's/^ *(Compiling|Checking|Documenting) ([^ ]+) .*/\2/p' "$work/check-$1.log"
        cat "$work/lint"
    } | grep '^mcpref-' | sort -u | xargs
}

# The record of a project, and the check that compares the template's crates with it. Each case breaks the
# project in one way, expects the check to say so, and puts the project back.
crates_differ() {
    if node scripts/check-template-crates.mjs >"$work/log" 2>&1; then fail "the check of the template's crates passed, and not: $*"; fi
    for want in "$@"; do
        grep -qF -- "$want" "$work/log" || fail "the check of the template's crates did not say '$want', and said: $(cat "$work/log")"
    done
}
check_record() {
    local name="$1" version
    version="$(sed -n '/^\[workspace\.package\]/,/^$/s/^version = "\(.*\)"$/\1/p' "$work/template/Cargo.toml")"
    cd "$work/$name"
    for line in "version = \"$version\"" "name = \"$name\"" 'namespace = "com.example"' 'description = "A server"' 'features = ["stdio"]'; do
        grep -qxF -- "$line" template.toml || fail "the record of $name lacks the line: $line"
    done
    for crate in $template_crates; do
        grep -qxF "[crates.$crate]" template.toml || fail "the record of $name lacks the crate $crate"
    done
    node scripts/check-template-crates.mjs >"$work/log" 2>&1 || fail "$name does not pass the check of the template's crates: $(cat "$work/log")"
    # One byte of one file, and the file keeps its length. The step is one of `just check`.
    printf 'X' | dd of=crates/mcpref-core/src/lib.rs bs=1 conv=notrunc 2>/dev/null
    if just docs-lint >"$work/log" 2>&1; then fail "$name passed 'just docs-lint' with a changed crate of the template"; fi
    grep -qF 'the crate mcpref-core of the template is not as the record says' "$work/log" || fail "'just docs-lint' in $name gave: $(cat "$work/log")"
    crates_differ 'the crate mcpref-core of the template' 'src/lib.rs: changed'
    git checkout -- crates/mcpref-core/src/lib.rs
    : >crates/mcpref-core/src/added.rs
    crates_differ 'the crate mcpref-core of the template' 'src/added.rs: added'
    rm crates/mcpref-core/src/added.rs
    rm crates/mcpref-stdio/Cargo.toml
    crates_differ 'the crate mcpref-stdio of the template' 'Cargo.toml: removed'
    git checkout -- crates/mcpref-stdio/Cargo.toml
    # A crate that this project does not build is checked too.
    mv crates/mcpref-apps "$work/held"
    crates_differ 'the crate mcpref-apps of the template is missing'
    mv "$work/held" crates/mcpref-apps
    mkdir crates/mcpref-mine
    : >crates/mcpref-mine/Cargo.toml
    crates_differ 'crates/mcpref-mine is named as a crate of the template'
    rm -r crates/mcpref-mine
    mv template.toml "$work/held"
    crates_differ 'there is no template.toml' 'git restore template.toml'
    mv "$work/held" template.toml
    echo 'not a record' >>template.toml
    crates_differ 'of template.toml cannot be read' 'git restore template.toml'
    git checkout -- template.toml
    # Build output, and a file that Git ignores, are not part of a crate.
    mkdir crates/mcpref-core/target
    : >crates/mcpref-core/target/built
    : >crates/mcpref-core/src/notes.log
    node scripts/check-template-crates.mjs >"$work/log" 2>&1 || fail "the check of the template's crates counts a file that Git ignores: $(cat "$work/log")"
    rm -r crates/mcpref-core/target crates/mcpref-core/src/notes.log
    [ -z "$(git status --porcelain | grep -v '^A ' || true)" ] || fail "a case for the record of $name left a change behind"
    cd - >/dev/null
}

# The update of a project from a newer copy of the template. First each case that has to stop before any change,
# then a dry run, then two updates.
commit() {
    git add -A
    git -c user.name=check -c user.email=check@example.invalid -c commit.gpgsign=false commit --quiet --no-verify --message "$1"
}
# Every file that an update may not touch, with a digest: all but the crates of the template and the record.
others() {
    find . -path ./.git -prune -o -path './crates/mcpref-*' -prune -o -type f ! -path ./template.toml -exec shasum -a 256 {} + | LC_ALL=C sort -k2
}
# Gives a copy of the template another version.
version_of() {
    sed -i.bak '/^\[workspace\.package\]$/,/^$/s/^version = ".*"$/version = "'"$2"'"/' "$1/Cargo.toml"
    rm "$1/Cargo.toml.bak"
    grep -qxF "version = \"$2\"" "$1/Cargo.toml" || fail "the copy of the template did not get the version $2"
}
# Expects the update to stop with these words, and to leave every file as Git has it.
update_stops() {
    local want="$1" state
    shift
    state="$(git status --porcelain --untracked-files=all)"
    if node scripts/update-template.mjs "$@" >"$work/log" 2>&1; then fail "the update from '$*' did not stop with: $want"; fi
    grep -qF -- "$want" "$work/log" || fail "the update from '$*' did not say '$want', and said: $(cat "$work/log")"
    [ "$state" = "$(git status --porcelain --untracked-files=all)" ] || fail "the update from '$*' stopped, and changed a file first"
    git diff --quiet || fail "the update from '$*' stopped, and changed a file first"
}
check_update() {
    local name="$1" newer="$work/newer" later="$work/later" crate
    cd "$work/$name"
    rm -rf "$newer" "$later"
    # A newer copy of the template: a higher version, a crate with a line more and a file more, a new crate, a
    # new shared dependency, and an entry in the changelog that is marked as breaking.
    cp -R "$work/template" "$newer"
    awk '{ print } /^\[workspace\.dependencies\]$/ { print "later-library = \"1.2.3\"" }' "$work/template/Cargo.toml" >"$newer/Cargo.toml"
    version_of "$newer" 999.0.0
    # shellcheck disable=SC2016 # The marks around the name are for Markdown.
    awk '{ print } /^## \[Unreleased\]$/ { print "\n### Changed\n\n- **Breaking:** `App::new` takes a fifth value.\n  Give it the time zone." }' \
        "$work/template/CHANGELOG.md" >"$newer/CHANGELOG.md"
    echo '// A later line.' >>"$newer/crates/mcpref-core/src/lib.rs"
    echo '// A later file.' >"$newer/crates/mcpref-stdio/src/later.rs"
    mkdir -p "$newer/crates/mcpref-later/src"
    printf '[package]\nname = "mcpref-later"\nversion = "999.0.0"\nedition = "2024"\n' >"$newer/crates/mcpref-later/Cargo.toml"
    echo '//! A later crate.' >"$newer/crates/mcpref-later/src/lib.rs"

    # Nothing is committed yet in this project.
    update_stops 'changes that are not committed' "$newer"
    commit 'The project as it was generated'
    : >notes.txt
    update_stops 'changes that are not committed' "$newer"
    rm notes.txt
    # A crate of the template that was edited stops the update, also when the edit is committed.
    echo '// An edit of the owner.' >>crates/mcpref-core/src/lib.rs
    commit 'An edit in a crate of the template'
    update_stops 'src/lib.rs: changed' "$newer"
    git reset --quiet --hard HEAD~1
    update_stops 'is not a copy of the template' "$work/template/crates"
    update_stops 'usage:'
    update_stops 'outside this project' .
    # The same version is no update, and a dry run changes nothing.
    node scripts/update-template.mjs "$work/template" >"$work/log" 2>&1 || fail "the update from the same version gave: $(cat "$work/log")"
    grep -qF 'Nothing to do' "$work/log" || fail "the update from the same version gave: $(cat "$work/log")"
    node scripts/update-template.mjs "$newer" --dry-run >"$work/log" 2>&1 || fail "the dry run gave: $(cat "$work/log")"
    for want in 'to version 999.0.0' 'replace  mcpref-core' 'replace  mcpref-stdio' 'add      mcpref-later' 'Nothing was changed'; do
        grep -qF -- "$want" "$work/log" || fail "the dry run did not say '$want', and said: $(cat "$work/log")"
    done
    [ -z "$(git status --porcelain --untracked-files=all)" ] || fail "the same version or the dry run changed a file"

    others >"$work/before"
    node scripts/update-template.mjs "$newer" >"$work/log" 2>&1 || fail "the update gave: $(cat "$work/log")"
    # shellcheck disable=SC2016
    for want in 'later-library = "1.2.3"' '**Breaking:** `App::new` takes a fifth value.' 'Give it the time zone.'; do
        grep -qF -- "$want" "$work/log" || fail "the update did not report '$want', and said: $(cat "$work/log")"
    done
    others | cmp -s "$work/before" - || fail "the update changed a file outside the crates of the template and the record"
    if git status --porcelain --untracked-files=all | cut -c4- | grep -vE '^(crates/mcpref-[a-z0-9-]+/|template\.toml$)'; then fail "the update changed a file that is not its own"; fi
    for crate in $template_crates mcpref-later; do
        diff -r "$newer/crates/$crate" "crates/$crate" >"$work/log" || fail "after the update, the crate $crate is not the newer one: $(cat "$work/log")"
    done
    grep -qxF 'version = "999.0.0"' template.toml || fail "the record of $name does not have the newer version"
    grep -qxF "name = \"$name\"" template.toml || fail "the record of $name lost an answer"
    node scripts/check-template-crates.mjs >"$work/log" 2>&1 || fail "after the update, $name does not pass the check of the template's crates: $(cat "$work/log")"
    cargo metadata --locked --format-version 1 >/dev/null
    commit 'An update from the template'
    just check

    # A still later copy without the new crate: the update removes the folder.
    cp -R "$newer" "$later"
    version_of "$later" 1000.0.0
    rm -r "$later/crates/mcpref-later"
    node scripts/update-template.mjs "$later" >"$work/log" 2>&1 || fail "the second update gave: $(cat "$work/log")"
    grep -qF 'remove   mcpref-later' "$work/log" || fail "the second update gave: $(cat "$work/log")"
    [ ! -e crates/mcpref-later ] || fail "the second update left the crate that the template no longer has"
    node scripts/check-template-crates.mjs >"$work/log" 2>&1 || fail "after the second update, $name gave: $(cat "$work/log")"
    commit 'A second update from the template'
    # An older copy is no update either.
    node scripts/update-template.mjs "$newer" >"$work/log" 2>&1 || fail "the update from an older version gave: $(cat "$work/log")"
    grep -qF 'an older one' "$work/log" || fail "the update from an older version gave: $(cat "$work/log")"
    [ -z "$(git status --porcelain --untracked-files=all)" ] || fail "the update from an older version changed a file"
    cd - >/dev/null
}

generate my-smallest "A server" com.example stdio || fail "$(cat "$work/log")"
check my-smallest '(mcpref|my[-_]smallest)[-_](https?|auth|tools|custom(-events)?|example|testkit|content(-oci(-fetch)?)?|resources|prompts|skills|completion|input|tasks|apps|subscriptions|events|server-card|telemetry)' \
    'feature = "(https?|auth|tools|example|content(-oci(-fetch)?)?|resources|prompts|skills|completion|input|tasks|apps|subscriptions|events(-webhook)?|server-card|telemetry)"' 'mount-content|content\.Dockerfile|ask-the-user|run-long-work|show-a-page|publish-a-card|publish-events|send-events|report-changes|serve-over-http|check-callers|let-programs-in|let-a-company|test-issuer|watch-the-server'
# A crate that was not chosen is in the project, and nothing there builds it.
smallest="$(built my-smallest)" || exit 1
[ "$smallest" = "mcpref-core mcpref-server mcpref-stdio" ] || fail "my-smallest builds: $smallest"
check_record my-smallest
check_update my-smallest

generate my-small "A server" org.example.tools-team stdio,http,tools,tasks || fail "$(cat "$work/log")"
check my-small '(mcpref|my[-_]small)[-_](https|auth|example|content(-oci(-fetch)?)?|resources|prompts|skills|completion|input|apps|subscriptions|events|server-card|telemetry)' 'feature = "(https|auth|example|content(-oci(-fetch)?)?|resources|prompts|skills|completion|input|apps|subscriptions|events(-webhook)?|server-card|telemetry)"' 'publish-a-card|publish-events|send-events|check-callers|let-programs-in|let-a-company|test-issuer|watch-the-server'
(
    cd "$work/my-small"
    # A feature of the template is not made a second time: neither one that is on, nor one that was left out.
    # `tools` is not tried here: the older rule for the protocol's names refuses it first.
    for taken in http example custom custom-events; do
        if just new feature "$taken" >"$work/log" 2>&1; then fail "'just new feature $taken' made a second $taken"; fi
        # A crate of the project's own that is there already is refused in other words.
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
    # A tool of the project that breaks a rule of the safety kit stops the project's own checks. The test is the
    # program's, and it reads every tool that the program offers.
    just new tool unsafe_tool
    sed -i.bak '/The text to give back/d' crates/my-small-custom/src/unsafe_tool.rs
    rm crates/my-small-custom/src/unsafe_tool.rs.bak
    if cargo test --locked -p my-small --test safety >"$work/log" 2>&1; then fail "my-small passed its safety test with a tool that breaks a rule"; fi
    grep -qF "my_small_unsafe_tool: its argument 'text' has no description" "$work/log" || fail "the safety test of my-small gave: $(tail -20 "$work/log")"
    rm crates/my-small-custom/src/unsafe_tool.rs
    git checkout -- crates/my-small-custom/src/lib.rs
    [ -z "$(git status --porcelain | grep -v '^A ' || true)" ] || fail "the unsafe tool of my-small is not gone"
    # `release` runs `gate`, which runs `check`.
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
)

# No page or script may count on the transport that was not chosen.
generate web-only "A server" com.example http,skills,prompts || fail "$(cat "$work/log")"
check web-only '(mcpref|web[-_]only)[-_]stdio' '(web-only|--) stdio' 'FEATURES=[a-z,]*(stdio|tools)'
(cd "$work/web-only" && just container)
# The image of the content is the project's, though its name ends as that of a crate of the template does.
grep -q -- '--tag web-only-content ' "$work/web-only/content.Dockerfile" || fail "web-only names the image of its content: $(grep -e --tag "$work/web-only/content.Dockerfile")"

# The first feature turns a transport on, so no other is needed.
generate by-auth "A server" org.example.tools-team auth,apps,server-card,events || fail "$(cat "$work/log")"
check by-auth 'events[-_]webhook' 'send-events'
# A new feature is named after the program in each check, and the crate `mcpref-server-card` keeps its name.
(
    cd "$work/by-auth"
    just new feature odd-jobs
    # The new feature is the project's, so no crate of the template changes for it.
    for crate in $template_crates; do
        diff -r "$work/template/crates/$crate" "crates/$crate" >"$work/log" || fail "'just new feature' changed the crate $crate: $(cat "$work/log")"
    done
    grep -oE -- '-p [a-z0-9-]+' justfile | cut -d' ' -f2 | sort -u | while read -r crate; do
        [ -d "crates/$crate" ] || fail "by-auth names the crate $crate in its justfile, and has none"
    done
    for recipe in 'cargo test' 'cargo llvm-cov' 'cargo fmt' 'cargo clippy' 'cargo doc' 'cargo +1.95 check'; do
        grep -F -- "$recipe -p " justfile >"$work/lines" || fail "by-auth has no line in its justfile for: $recipe"
        if grep -qvF -- '-p by-auth -p by-auth-odd-jobs ' "$work/lines"; then fail "by-auth does not name the new crate for: $recipe"; fi
    done
    grep -qF -- '-p mcpref-server-card ' justfile || fail "by-auth no longer names the crate mcpref-server-card"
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
# The project has to stop for that reason, and not for another one.
grep -qF '#artifact-invalid"' "$work/log" || fail "a layout under another digest did not give the error artifact-invalid: $(cat "$work/log")"
grep -qF "the layout has no manifest with the digest '$other'" "$work/log" || fail "a layout under another digest gave another reason: $(cat "$work/log")"
echo "ok: the project serves an OCI layout under the domain of its mount"
echo "ok: five projects were generated and passed their own checks"
