#!/bin/sh
# Build the website: `scripts/build.sh OUTPUT`, where OUTPUT does not exist yet.
# Downloads the generator once per version from https://github.com/SichangHe/site_engine/releases.
# To change the version, or go back to an earlier one, change these two lines.
version=v0.1.0
sha256=5da0016a9d022286a50f84c2ea6a2a64bd7c16ffe8c9acf5d3e239a12020e757
set -eu
root=$(dirname "$0")/..
engine=${XDG_CACHE_HOME:-$HOME/.cache}/site_engine/$version
if ! echo "$sha256  $engine" | sha256sum --check --status 2>/dev/null; then
    mkdir -p "$(dirname "$engine")"
    download=$(mktemp "$engine.XXXXXX")
    trap 'rm -f "$download"' EXIT
    curl -fsSL --retry 3 -o "$download" "https://github.com/SichangHe/site_engine/releases/download/$version/site_engine-x86_64-unknown-linux-musl"
    echo "$sha256  $download" | sha256sum --check --status || { echo "site_engine $version does not match its checksum" >&2; exit 1; }
    chmod 755 "$download"
    mv "$download" "$engine"
fi
"$engine" "$root" "$1"
