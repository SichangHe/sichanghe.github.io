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
