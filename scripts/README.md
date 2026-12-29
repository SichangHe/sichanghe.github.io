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
  - `page.html`: page template; holes `{{description}}` and `{{title_prefix}}` need the generator that lists section pages; holes written `{{name}}`; `toc.js`: sidebar
  - `footers/NAME.html`: appended to every page under `src/NAME/`
  - `vendor/`: styles and scripts copied from mdBook 0.5.4 (MPL-2.0) and its bundled highlight.js and clipboard.js
  - `js/`: search box, page contents, scroll position, shortcuts
    - Ctrl/Command+B toggles the sidebar; Ctrl/Command+Shift+B shows the page contents

## `fetch_assets.sh`

Binary files (images, PDFs) are not committed.
They live in the [`assets` release](https://github.com/SichangHe/sichanghe.github.io/releases/tag/assets);
run `scripts/fetch_assets.sh` before building to download them into place.
To add one, upload it to that release and add a line to the script.

## Settled by the human: do not ask or propose again

Only a strong new case reopens one of these.
- the "Don't click" button on the front page stays: 🧑 "It is something special that others don't do."
- the opinions on the About page stay: 🧑 "We can have opinions."
- news says when something started, not when it ended: 🧑 "We just need to say when we started."
- the CV page may be small on a phone: 🧑 "that's how CVs behave"
- all pages stay in one `src/SUMMARY.md`: 🧑 "having everything in one list is nice because you can just do a search within the file"

## Before you change something: past problems

`scripts/check_site.sh` runs in each deploy and stops one that repeats a past problem of `deploy.yml`, the linked repositories, links to folders, or search engines; its messages say what to keep.
`scripts/test_theme.py` tries search, the shortcuts and typing Chinese in a real browser on GitHub, whenever `theme/` changes; it does not stop a deploy.

What they do not cover:
- before a linked repository is hidden, renamed or deleted: first remove its submodule, its links in `src/` and its lines in `src/SUMMARY.md`, and publish
  - otherwise the next build fails, and the site shows the old pages until one succeeds
  - build files on GitHub keep the old pages for 1 more day; anyone with a GitHub account can download them
- link to `a/`, not `a/index.html`: both open the page, but people and search engines should see one address
- a local build warns about some 27 missing files when the submodules are not checked out; on GitHub they are, so do not "fix" the links
- after a style change, a returning visitor can see the old style for up to 10 minutes: reload without cache before looking for a bug
- the comments under a page in `news/` or `blogs/` belong to its tab title: renaming the page in `src/SUMMARY.md` hides them
- keep pages small (Dec 29: the front page takes 93 KB, before 226 KB)
  - check: Lighthouse, Google's test tool, `npx lighthouse@12.6.1 URL`; on Dec 29 it gave 100 of 100 for performance and for SEO on the front page, About and the Git note
  - `build.sh` joins the styles and scripts, and drops formula styles and code highlighting from pages without formulas or code: a new style or script file must be named there
  - no pictures or fonts from other websites: each costs a new connection; pictures in WebP with `width` and `height`, so that the text does not jump
  - fonts in `vendor/fonts/`, split by the letters named in `theme/css/fonts.css`, made with `pyftsubset --no-hinting --desubroutinize` from KaTeX 0.18.5 (`text`, `text_symbols`), CMU Serif from the npm package `computer-modern` 0.1.3 (`text_accents`) and `@fontsource/jetbrains-mono` 5.2.5 (`code`)
- known, left as is
  - without JavaScript, the sidebar shows only a link to the home page
