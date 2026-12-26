# Resource usage
(authored by agents unless marked 🧑)

## Website build
2026-12-26. `scripts/build.sh` downloads the generator once per version (5 MB). A full build then takes about 1 s on one thread, reads each repository's Git log once and writes one new output directory. A deploy on GitHub takes about 40 s; it also downloads up to 7 assets with `scripts/fetch_assets.sh` and minifies HTML and CSS.
