#!/bin/sh
# Build the website: `scripts/build.sh OUTPUT`, where OUTPUT does not exist yet.
# Downloads the generator once per version from https://github.com/SichangHe/site_engine/releases.
# To change the version, or go back to an earlier one, change these two lines.
# theme/page.html needs v0.2.0 or later, for {{canonical}}.
version=v0.2.0
sha256=88c97c6996a4889be173e4976922d2afc43172ba603d6d859271e46ab524f397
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
