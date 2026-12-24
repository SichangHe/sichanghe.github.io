# Homepage build
(authored by agents unless marked 🧑)

- build: `cargo run --release --manifest-path engine/Cargo.toml -- . _site/html`
  - needs Git, full Git history, and an output directory that does not exist yet
- `engine/`: the website generator
  - `src/SUMMARY.md` lists the published pages and orders the sidebar; `foo.md` becomes `foo.html`, `README.md` becomes `index.html`
    - a big section has its own contents file, e.g. `src/notes/research/SUMMARY.md`; the main file links to it, and its links are relative to it
    - stops and names the line, because a page would otherwise be lost: an entry that is not a link, a page outside the nested list, a part title or separator, the same page twice
    - publishes the title alone and warns: a listed file that does not exist
  - `{{#include PATH}}` inserts another file, also inside a line or an included file; `\{{#include PATH}}` shows the command itself
    - other mdBook commands and a part of a file (`PATH:1:5`) are not supported: they stay in the text, with a warning
  - warnings appear on the GitHub page of the build and never stop publishing
  - Markdown and math: `md_render` in the `mdbook_ls` repository, pinned by commit; shared with the live preview
  - edit time: last commit that touched the file, read in one pass per repository; symbolic links use the history of the repository they point into
  - writes `sitemap.xml` for search engines, `site_map.html` for people, `search.json` for the search box
  - warns about links inside the site that lead nowhere
  - pages hidden by `src/robots.txt` stay out of `sitemap.xml` and of the list of recently edited pages
  - `print.html` and `toc.html`, made by mdBook before, redirect to the site map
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
