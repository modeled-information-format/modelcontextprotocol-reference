#!/usr/bin/env bash
# Pack the committed source, an SBOM of its dependencies, and checksums.txt.
# The same commit always gives the same archive.
#
# usage: scripts/pack-source.sh FOLDER
# exit:  0 ok, 2 usage, 4 the folder is not empty or a file is missing
set -euo pipefail

if [ "$#" -ne 1 ]; then
    echo "usage: scripts/pack-source.sh FOLDER" >&2
    exit 2
fi
mkdir -p "$1"
out="$(cd "$1" && pwd)"
if [ -n "$(ls -A "$out")" ]; then
    echo "pack-source: $out is not empty" >&2
    exit 4
fi
cd "$(dirname "$0")/.."

version="$(scripts/manifest-version.sh)"
name="$(basename "$(git config --get remote.origin.url)" .git)-$version"
git archive --format=tar --prefix="$name/" HEAD | gzip -n >"$out/$name.tar.gz"

# One SBOM for the whole workspace: that of the program, which depends on every crate.
cargo cyclonedx --format json --all-features --override-filename sbom.cdx
sbom="crates/mcpref-server/sbom.cdx.json"
if [ ! -f "$sbom" ]; then
    echo "pack-source: $sbom was not written" >&2
    exit 4
fi
mv "$sbom" "$out/sbom.cdx.json"
find crates -name sbom.cdx.json -delete

cd "$out"
shasum -a 256 -- *.tar.gz sbom.cdx.json >checksums.txt
