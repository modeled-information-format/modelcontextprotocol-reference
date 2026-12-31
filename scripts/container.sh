#!/usr/bin/env bash
# Builds the image for x86-64 and ARM64, and runs each one with a read-only file system, no Linux
# capabilities, and no root user, and with no network unless it serves HTTP. Needs Docker, which has to run programs for both.
#
# usage: scripts/container.sh [FEATURES]      FEATURES is a list for Cargo, such as stdio,tools
# exit:  0 ok, 1 a check failed, 4 Docker is not running
set -euo pipefail
cd "$(dirname "$0")/.."

features="${1:-}"
image="local-check-$$"
name="local-check-$$"
work="$(mktemp -d)"
mkdir "$work/public"
helper=""
clean() {
    if [ -n "$helper" ]; then
        kill "$helper" 2>/dev/null || true
        wait "$helper" 2>/dev/null || true
    fi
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
limits=(--read-only --cap-drop ALL --security-opt no-new-privileges)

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

meta='"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"check","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}}'
discover="$(printf '{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{%s}}' "$meta")"
# What the program offers when it runs over standard input and output, with nothing else.
ask_first() {
    docker run --rm --interactive --platform "linux/$1" "${limits[@]}" --network none "$image:$1" stdio <<<"$discover" 2>"$work/log"
}

# only: content
# The server has to serve each file in the folder content, of every kind that is built in.
content=()
docker run --rm --platform linux/arm64 --network none "$image:arm64" stdio --help >"$work/stdio" 2>/dev/null || true
if grep -q -- --content "$work/stdio"; then
    # Some people's files can be read by nobody else, and the server runs as another user.
    cp -R content "$work/content"
    offered="$(ask_first arm64)" || fail "arm64: the program failed: $(cat "$work/log")"
    for folder in "$work"/content/*; do
        case "$offered" in *"\"${folder##*/}\":{"* | *"/${folder##*/}\":{"*) ;; *) rm -r "$folder" ;; esac
    done
    chmod -R go= "$work/content"
    docker buildx build --quiet --load --file content.Dockerfile --tag "$image:content" "$work/content" >/dev/null
    files_of "$image:content" none
    docker rm "$name" >/dev/null
    (cd "$work/content" && find . -type f | sed 's|^\./||' | sort) | diff - "$work/files" ||
        fail "the content image does not hold the files of the folder content, and only those"
    content=(--mount "type=image,source=$image:content,destination=/content")
fi
# end: content

# only: content-oci
# The same files as an OCI layout, which the server reads itself. It is built here, so that no fixture holds one.
layout=()
if [ ${#content[@]} -gt 0 ] && grep -q -- --mount "$work/stdio"; then
    mkdir "$work/layout"
    docker buildx build --quiet --provenance=false --file content.Dockerfile \
        --output "type=oci,dest=$work/layout.tar" "$work/content" >/dev/null || fail "no layout of the folder content"
    tar -xf "$work/layout.tar" -C "$work/layout"
    digest="$(node -p 'JSON.parse(require("fs").readFileSync(process.argv[1])).manifests[0].digest' "$work/layout/index.json")"
    # The server runs as another user, and gets the folder to read and not to write.
    chmod -R a+rX "$work/layout"
    layout=(--volume "$work/layout:/layout:ro")
fi
# end: content-oci

# only: auth
# An issuer on this computer, with a certificate that no public authority signed.
public=https://mcp.example.com/mcp
issuer=""
docker run --rm --platform linux/arm64 --network none "$image:arm64" http --help >"$work/http" 2>/dev/null || true
if grep -q -- --issuer "$work/http"; then
    host=host.docker.internal
    # Docker Desktop reaches the address of this computer itself, and Docker on Linux that of its own network.
    address=127.0.0.1
    [ "$(uname)" != Linux ] || address="$(docker network inspect bridge --format '{{(index .IPAM.Config 0).Gateway}}')"
    mkdir "$work/issuer"
    (
        cd "$work/issuer"
        ec=(-newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes)
        openssl req -x509 "${ec[@]}" -days 2 -subj "/CN=Test authority" -keyout ca.key -out ../public/ca.pem
        openssl req "${ec[@]}" -subj "/CN=$host" -keyout issuer.key -out issuer.csr
        printf 'subjectAltName=DNS:%s\n' "$host" >names
        openssl x509 -req -in issuer.csr -CA ../public/ca.pem -CAkey ca.key -CAcreateserial -days 2 -extfile names -out issuer.pem
    ) 2>"$work/log" || fail "no certificate for the test: $(cat "$work/log")"
    chmod -R a+rX "$work/public"
    node scripts/test-issuer.mjs "$work/issuer" "$address" "$host" "$public" &
    helper=$!
    for _ in $(seq 1 50); do [ -f "$work/issuer/address" ] || sleep 0.1; done
    issuer="$(cat "$work/issuer/address")" || fail "the test issuer did not start"
fi
# end: auth

for arch in amd64 arm64; do
    run=(docker run --rm --interactive --platform "linux/$arch" "${limits[@]}" --network none "$image:$arch")

    # The image holds the program and nothing else.
    files_of --platform "linux/$arch" "$image:$arch"
    docker cp -q "$name:/server" "$work/server"
    docker rm "$name" >/dev/null
    [ "$(cat "$work/files")" = server ] || fail "$arch: the image holds more than the program: $(cat "$work/files")"
    case "$arch" in amd64) machine="3e 00" ;; *) machine="b7 00" ;; esac
    [ "$(od -An -tx1 -j18 -N2 "$work/server" | xargs)" = "$machine" ] || fail "$arch: built for another processor"
    [ "$(docker image inspect --format '{{.Config.User}}' "$image:$arch")" = 65532:65532 ] || fail "$arch: runs as another user"

    # `scratch` has no loader and no libraries, so a program that starts is static.
    "${run[@]}" --help >"$work/help" || fail "$arch: the program does not start"
    has() { grep -qE "^  $1( |$)" "$work/help"; }
    expect() {
        case "$1" in *'"supportedVersions":["2026-07-28"]'*) ;; *) fail "$arch: unexpected answer: $1" ;; esac
    }
    if has stdio; then
        answer="$(ask_first "$arch")" || fail "$arch: the program failed: $(cat "$work/log")"
        expect "$answer"
    fi

    # only: content
    # A file that cannot be served would stop the server, and one that is lost would change the number.
    # Counts what the server lists of one kind, from a source: served KIND WORD OPTION... -- ARGUMENT...
    # WORD is in the URI or the name of each one that counts.
    served() {
        local kind="$1" word="$2" cursor="" page
        shift 2
        local docker=()
        while [ "$1" != -- ]; do
            docker+=("$1")
            shift
        done
        shift
        got=0
        while :; do
            answer="$(printf '{"jsonrpc":"2.0","id":1,"method":"%s/list","params":{%s%s}}\n' "$kind" "$cursor" "$meta" |
                docker run --rm --interactive --platform "linux/$arch" "${limits[@]}" --network none "${docker[@]}" "$image:$arch" \
                    stdio "$@" 2>"$work/log")" || fail "$arch: with content, the program failed: $(cat "$work/log")"
            page="$(node -p 'const r = JSON.parse(require("fs").readFileSync(0)).result; r[process.argv[1]].filter((one) => !one.uri?.startsWith("ui://") && (one.uri ?? one.name).includes(process.argv[2])).length + " " + (r.nextCursor ?? "")' "$kind" "$word" <<<"$answer")"
            got=$((got + ${page%% *}))
            [ -n "${page#* }" ] || break
            cursor="\"cursor\":\"${page#* }\","
        done
    }
    for kind in resources prompts skills; do
        if [ ${#content[@]} -eq 0 ] || [ ! -d "$work/content/$kind" ]; then continue; fi
        want="$(cd "$work/content" && find "$kind" -type f ! -path resources/resources.toml ! -path 'skills/*' | wc -l | xargs)"
        # The list of resources has the main file of each skill too.
        # only: skills
        if [ "$kind" != prompts ] && [ -d "$work/content/skills" ]; then
            want=$((want + $(find "$work/content/skills" -name SKILL.md | wc -l)))
        fi
        # end: skills
        # The pages of tools are resources too, and they are in the program and not in the folder.
        served "$kind" "" "${content[@]}" -- --content /content
        [ "$got" = "$want" ] || fail "$arch: $want files are mounted as $kind, and $got are served: $answer"
        echo "ok: $arch serves $got of the $kind in the mounted content image"
        # only: content-oci
        # The layout holds the same files, and the server gives each one the domain of its mount.
        if [ ${#layout[@]} -gt 0 ]; then
            served "$kind" handbook "${layout[@]}" -- --mount "type=oci,source=/layout@$digest,domain=handbook"
            [ "$got" = "$want" ] || fail "$arch: $want files of the layout are $kind, and $got are served under the domain: $answer"
            grep -q '"event":"mount_loaded"' "$work/log" || fail "$arch: the log does not say that the mount is loaded"
            echo "ok: $arch serves $got of the $kind in the mounted layout"
        fi
        # end: content-oci
    done
    # end: content

    started() {
        for _ in $(seq 1 50); do
            docker logs "$name" 2>&1 | grep -q "$1" && return
            sleep 0.1
        done
        fail "$arch: it did not start: $(docker logs "$name" 2>&1)"
    }
    # As process 1, it has to stop by itself when the platform asks.
    stops() {
        docker stop --time 10 "$name" >/dev/null
        code="$(docker inspect --format '{{.State.ExitCode}}' "$name")"
        docker rm "$name" >/dev/null
        [ "$code" = 0 ] || fail "$arch: it did not stop when asked, and ended with $code"
    }
    if has stdio; then
        docker run --detach --interactive --name "$name" --platform "linux/$arch" "${limits[@]}" --network none "$image:$arch" stdio >/dev/null
        started server_started
        stops
    fi
    # Starts it on the network, with these options, and finds where it can be reached.
    serve() {
        options=(http --listen 0.0.0.0:8080 "$@")
        key=()
        "${run[@]}" http --help >"$work/http"
        if grep -q -- --state-key-file "$work/http"; then
            openssl rand -hex 32 >"$work/key"
            chmod a+r "$work/key"
            key=(--volume "$work/key:/key:ro")
            options+=(--state-key-file /key)
        fi
        docker run --detach --name "$name" --platform "linux/$arch" "${limits[@]}" --network bridge \
            --add-host host.docker.internal:host-gateway --volume "$work/public:/public:ro" \
            --publish 127.0.0.1::8080 ${key[@]+"${key[@]}"} "$image:$arch" "${options[@]}" >/dev/null
        started http_listening
        at="http://$(docker port "$name" 8080/tcp | head -1)"
        curl --silent --fail --max-time 10 "$at/readyz" || fail "$arch: it is not ready"
    }
    ask() {
        curl --silent --max-time 20 "$at/mcp" --data "$discover" --header 'Content-Type: application/json' \
            --header 'Accept: application/json, text/event-stream' --header 'MCP-Protocol-Version: 2026-07-28' \
            --header 'Mcp-Method: server/discover' "$@"
    }
    if has http; then
        serve --public-url http://localhost:8080/mcp --allow-no-authorization --allow-plain-http
        answer="$(ask --fail)" || fail "$arch: no answer over HTTP"
        expect "$answer"
        stops
        echo "ok: $arch answers over HTTP"
    fi
    # only: auth
    # To check a token, the program calls the issuer over HTTPS, and trusts only the added certificate.
    if [ -n "$issuer" ]; then
        serve --public-url "$public" --issuer "$issuer" --ca-file /public/ca.pem --client-credentials --enterprise-managed
        status="$(ask --output /dev/null --write-out '%{http_code}')"
        [ "$status" = 401 ] || fail "$arch: without a token, the answer has the status $status"
        answer="$(ask --header "Authorization: Bearer $(cat "$work/issuer/token")")" || fail "$arch: no answer to a token"
        expect "$answer"
        for extension in oauth-client-credentials enterprise-managed-authorization; do
            [[ "$answer" == *"\"io.modelcontextprotocol/$extension\""* ]] || fail "$arch: $extension is not listed: $answer"
        done
        stops
        echo "ok: $arch checks a token with an issuer that has a private certificate"
    fi
    # end: auth

    size="$(wc -c <"$work/server" | xargs)"
    echo "ok: $arch, $((size / 1024)) KiB"
done
