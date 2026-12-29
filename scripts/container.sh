#!/usr/bin/env bash
# Builds the image for x86-64 and ARM64, and runs each one with a read-only file system, no Linux
# capabilities, no network, and no root user. Needs Docker, which has to run programs for both.
#
# usage: scripts/container.sh [FEATURES]      FEATURES is a list for Cargo, such as stdio,tools
# exit:  0 ok, 1 a check failed, 4 Docker is not running
set -euo pipefail
cd "$(dirname "$0")/.."

features="${1:-}"
image="local-check-$$"
name="local-check-$$"
work="$(mktemp -d)"
clean() {
    docker rm -f "$name" >/dev/null 2>&1 || true
    docker image rm -f "$image:amd64" "$image:arm64" "$image:content" >/dev/null 2>&1 || true
    rm -rf "$work"
}
trap clean EXIT

fail() {
    echo "container: $1" >&2
    exit 1
}
if ! docker info >/dev/null 2>&1; then
    echo "container: Docker is not running; start it and try again" >&2
    exit 4
fi
limits=(--read-only --cap-drop ALL --security-opt no-new-privileges --network none)

build() {
    docker buildx build --quiet --load --platform "linux/$1" --build-arg "FEATURES=$features" \
        --tag "$image:$1" . >/dev/null
}
build amd64 &
other=$!
build arm64 || fail "arm64: the build failed"
wait "$other" || fail "amd64: the build failed"

# The files of an exported image, without the empty places that Docker itself adds.
files_of() {
    docker create --name "$name" "$@" >/dev/null
    docker export "$name" | tar -tf - | grep -vE '^(\.dockerenv|dev/.*|proc/|sys/|etc/.*)$|/$' | sort >"$work/files" || true
}

# only: content
# With the default features, the server has to serve each file in the folder content.
content=()
if [ -z "$features" ]; then
    # Some people's files can be read by nobody else, and the server runs as another user.
    cp -R content "$work/content"
    chmod -R go= "$work/content"
    docker buildx build --quiet --load --file content.Dockerfile --tag "$image:content" "$work/content" >/dev/null
    files_of "$image:content" none
    docker rm "$name" >/dev/null
    (cd content && find . -type f | sed 's|^\./||' | sort) | diff - "$work/files" ||
        fail "the content image does not hold the files of the folder content, and only those"
    content=(--mount "type=image,source=$image:content,destination=/content")
fi
# end: content

for arch in amd64 arm64; do
    run=(docker run --rm --interactive --platform "linux/$arch" "${limits[@]}" "$image:$arch")

    # The image holds the program and nothing else.
    files_of --platform "linux/$arch" "$image:$arch"
    docker cp -q "$name:/server" "$work/server"
    docker rm "$name" >/dev/null
    [ "$(cat "$work/files")" = server ] || fail "$arch: the image holds more than the program: $(cat "$work/files")"
    case "$arch" in amd64) machine="3e 00" ;; *) machine="b7 00" ;; esac
    [ "$(od -An -tx1 -j18 -N2 "$work/server" | xargs)" = "$machine" ] || fail "$arch: built for another processor"
    [ "$(docker image inspect --format '{{.Config.User}}' "$image:$arch")" = 65532:65532 ] || fail "$arch: runs as another user"

    # `scratch` has no loader and no libraries, so a program that starts is static.
    meta='"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"check","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}}'
    answer="$(printf '{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{%s}}\n' "$meta" | "${run[@]}" 2>"$work/log")" ||
        fail "$arch: the program failed: $(cat "$work/log")"
    case "$answer" in *'"supportedVersions":["2026-07-28"]'*) ;; *) fail "$arch: unexpected answer: $answer" ;; esac

    # only: content
    # A file that cannot be served would stop the server, and one that is lost would change the number.
    for kind in resources prompts; do
        if [ ${#content[@]} -eq 0 ] || [ ! -d "content/$kind" ]; then continue; fi
        want="$(find "content/$kind" -type f ! -path content/resources/resources.toml | wc -l | xargs)"
        got=0
        cursor=""
        while :; do
            answer="$(printf '{"jsonrpc":"2.0","id":1,"method":"%s/list","params":{%s%s}}\n' "$kind" "$cursor" "$meta" |
                docker run --rm --interactive --platform "linux/$arch" "${limits[@]}" "${content[@]}" "$image:$arch" \
                    stdio --content /content 2>"$work/log")" || fail "$arch: with content, the program failed: $(cat "$work/log")"
            page="$(node -p 'const r = JSON.parse(require("fs").readFileSync(0)).result; r[process.argv[1]].length + " " + (r.nextCursor ?? "")' "$kind" <<<"$answer")"
            got=$((got + ${page%% *}))
            [ -n "${page#* }" ] || break
            cursor="\"cursor\":\"${page#* }\","
        done
        [ "$got" = "$want" ] || fail "$arch: $want files are mounted as $kind, and $got are served: $answer"
        echo "ok: $arch serves $got of the $kind in the mounted content image"
    done
    # end: content

    # As process 1, it has to stop by itself when the platform asks.
    docker run --detach --interactive --name "$name" --platform "linux/$arch" "${limits[@]}" "$image:$arch" >/dev/null
    for _ in $(seq 1 50); do
        docker logs "$name" 2>&1 | grep -q server_started && break
        sleep 0.1
    done
    docker stop --time 10 "$name" >/dev/null
    code="$(docker inspect --format '{{.State.ExitCode}}' "$name")"
    docker rm "$name" >/dev/null
    [ "$code" = 0 ] || fail "$arch: it did not stop when asked, and ended with $code"

    size="$(wc -c <"$work/server" | xargs)"
    echo "ok: $arch, $((size / 1024)) KiB"
done
