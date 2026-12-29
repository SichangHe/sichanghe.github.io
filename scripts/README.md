# Homepage build
(authored by agents unless marked 🧑)

- build: `scripts/build.sh _site/html`, for deploys and on your own Linux machine (x86-64)
  - needs Git, full Git history, and an output directory that does not exist yet
  - look at the result: `python3 -m http.server -d _site/html`
- the website generator has [its own repository](https://github.com/SichangHe/site_engine), with its tests and what it does with `src/SUMMARY.md`, `{{#include PATH}}` and mistakes
  - `build.sh` downloads one fixed version and checks its SHA-256; to change the version or go back, change the two lines at its top
  - to try an unreleased generator: `cargo run --release --manifest-path PATH_TO_SITE_ENGINE/Cargo.toml -- . _site/html`
- warnings, e.g. about links inside the site that lead nowhere, appear on the GitHub page of the build and never stop publishing
- `theme/`
  - `page.html`: page template, holes written `{{name}}`; `toc.js`: sidebar
  - `footers/NAME.html`: appended to every page under `src/NAME/`
  - `vendor/`: styles and scripts copied from mdBook 0.5.4 (MPL-2.0) and its bundled highlight.js and clipboard.js
  - `js/`: search box, page contents, scroll position, shortcuts
    - Ctrl/Command+B toggles the sidebar; Ctrl/Command+Shift+B shows the page contents

## `fetch_assets.sh`

Binary files (images, PDFs) are not committed.
They live in the [`assets` release](https://github.com/SichangHe/sichanghe.github.io/releases/tag/assets);
run `scripts/fetch_assets.sh` before building to download them into place.
To add one, upload it to that release and add a line to the script.

## Before you change something: past problems

deploy, `.github/workflows/deploy.yml`
- keep `concurrency: github-pages` with `cancel-in-progress: false`: publishes 2 quick pushes one after the other
- keep `submodules: true` and `fetch-depth: 0`: linked repositories hold pages, and edit times come from the full Git history
- before a linked repository is hidden, renamed or deleted: first remove its submodule, its links in `src/` and its lines in `src/SUMMARY.md`, and publish
  - otherwise the next build fails, and the site shows the old pages until one succeeds
  - then delete older `github-pages` artifacts under Actions: anyone with a GitHub account can download them
- `linked/DeGenTWeb` stays on its branch `website`: compare before moving it, as newer commits of `main` change published pages
- a link in `src/` to a folder of a linked repository publishes all its files, also those no page mentions: link single files
- `rm _site/html/curriculum_vitae/index.html` is on purpose: the address belongs to another repository's pages
  - when that page leaves `src/SUMMARY.md`, remove the step too, or every deploy fails
- `build.sh` must `chmod 755` the generator: `mktemp` makes files only their owner can use

local build
- warns about some 27 missing files when the submodules are not checked out; on GitHub they are, so do not "fix" the links

search engines
- site maps are for search engines, not visitors: no site map page or link to one; `robots.txt` names `sitemap.xml` and `sitemap_pages.xml`
- a page needs one address: keep `{{canonical}}` in `theme/page.html`, and link to `a/`, not `a/index.html`

theme; no automatic test covers its JavaScript, so try these by hand
- search box: opens in view when the page is scrolled down; `git-lfs` and `"rust"` find pages; the query survives a reload
- shortcuts must ignore keys while Chinese is being typed: check `event.isComposing` first
- after a style change, a returning visitor can see the old style for up to 10 minutes: reload without cache before looking for a bug
- known, left as is
  - without JavaScript, the sidebar shows only a link to the home page
  - with the sidebar closed, `toc-toggle` shows nothing, because the page contents open inside the sidebar
