# Resource usage
(authored by agents unless marked 🧑)

2026-12-18 · `d5b5e989d6b0c7f83fa233498b6ba5eaebd3a1ae` · Static review of instruction edits and the Pages workflow.

Editing and publishing a small Markdown change uses Git and a network transfer. A push to main also triggers `.github/workflows/deploy.yml` on a hosted runner. It checks out history and submodules, installs tools including a Rust build, downloads up to 7 assets via `scripts/fetch_assets.sh`, builds the book and minifies generated HTML and CSS. The output scan is restricted to the built site. No repeated disk stress loop was apparent in those scripts. Cargo can use multiple cores. RAM and scratch peaks are unknown. Third-party internals were not audited.

## Dormant mdBook plugin migration

The site workflow pins mdBook 0.5.4. A single release metadata lookup should use little CPU and disk. The separate plugin checkouts were unavailable for review. This audit excludes their builds, tests and runtime checks. Rust builds can use all cores and write large artifact trees. Parallel chapter processing can increase peak memory. Dependency behavior, CPU limits, peak RAM and write volume remain unknown. Review each plugin revision and its build hooks before running it.

## Website generator

2026-12-23, branch `site_engine`. A full build took about 1 s and wrote one new output directory. It reads each repository's Git log once and runs on one thread. Compiling it took under a minute with 4 jobs. The Pages workflow no longer builds mdBook plugins.
