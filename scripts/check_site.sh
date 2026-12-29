#!/usr/bin/env bash
# Usage: check_site.sh OUTPUT
# Stops a deploy that would bring back a past problem of the website (see README.md).
# Runs on GitHub, on the finished OUTPUT of build.sh with all linked repositories; takes a second.
set -uo pipefail
cd "$(dirname "$0")/.."
out=$1
failed=0
fail() { echo "::error::$1"; failed=1; }

[ "$(git rev-parse --is-shallow-repository)" = false ] ||
    fail "Edit times need the full Git history: keep fetch-depth: 0 in deploy.yml."
grep -A2 'concurrency:' .github/workflows/deploy.yml | grep -q 'cancel-in-progress: false' ||
    fail "Two quick pushes must publish one after the other: keep cancel-in-progress: false in deploy.yml."
git config -f .gitmodules --get-regexp '\.path$' | {
    missing=0
    while read -r _ path; do [ -e "$path/.git" ] || { echo "$path"; missing=1; }; done
    exit $missing
} || fail "Linked repositories are not checked out: keep submodules: true in deploy.yml."
git -C linked/DeGenTWeb merge-base --is-ancestor HEAD origin/website ||
    fail "linked/DeGenTWeb must stay on its branch website: other branches change published pages."
folders=$(find src -type l -exec test -d {} \; -print)
[ -z "$folders" ] ||
    fail "Link single files: a link to a folder publishes all its files. Found: $folders"

# Whole files without a page of ours around them.
no_canonical='^(toc|print|google[0-9a-f]+|rain/index|curriculum_vitae/index)\.html$'
pages=$(cd "$out" && grep -rL --include='*.html' -E 'rel="?canonical' . | sed 's|^\./||' | grep -vE "$no_canonical")
[ -z "$pages" ] ||
    fail "Search engines need one address per page: keep {{canonical}} in theme/page.html. Missing in: $(echo "$pages" | head -3 | xargs)"
for map in sitemap.xml sitemap_pages.xml; do
    [ -s "$out/$map" ] && grep -q "^Sitemap: .*/$map$" "$out/robots.txt" || fail "robots.txt must name $map, and $map must exist."
done
pages=$(cd "$out" && grep -rlE --include='*.html' 'href="?[^" >]*(site_?map[^" >]*\.(html|xml))' . | head -3 | xargs)
[ -z "$pages" ] || fail "Site maps are for search engines: no page may link to one. Found in: $pages"
[ ! -e "$out/curriculum_vitae/index.html" ] ||
    fail "curriculum_vitae/ belongs to another repository's pages: remove its index.html before publishing."
exit $failed
