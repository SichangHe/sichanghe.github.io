#!/bin/sh
# Build the website: `scripts/build.sh OUTPUT`, where OUTPUT does not exist yet.
# Downloads the generator once per version from https://github.com/SichangHe/site_engine/releases.
# To change the version, or go back to an earlier one, change these two lines.
# theme/page.html needs v0.4.0 or later, for {{description}} and {{title_prefix}}.
version=v0.4.0
sha256=871bb2585f313bedf2049a309e0861b597195ad6a09e1712cef9152c9caf97c8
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
[ -e "$root/linked/DeGenTWeb/.git" ] || echo "Linked repositories are not checked out: warnings about their missing files are expected here, not on GitHub." >&2
"$engine" "$root" "$1"

# Fewer and smaller downloads for visitors.
cd "$1"
cat vendor/css/variables.css vendor/css/general.css vendor/css/chrome.css vendor/highlight.css css/fonts.css css/override.css > css/site.css
{ echo '@media print {'; cat vendor/css/print.css; echo '}'; } >> css/site.css
cat js/search.js vendor/book.js js/math.js js/scroll.js js/keyboard.js > js/site.js
rm -r vendor/css vendor/highlight.css vendor/book.js css/fonts.css css/override.css js/search.js js/math.js js/scroll.js js/keyboard.js
without() { find . -name '*.html' -exec grep -L "$1" {} + | tr '\n' '\0' | xargs -0r sed -i "/$2/d"; }
without 'class="katex' 'dist\/katex.min.css'
without '<pre' 'vendor\/clipboard.min.js\|vendor\/highlight.js'
