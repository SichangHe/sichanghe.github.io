<!-- authored by human unless marked 🤖 -->

If asked to git commit, use sane&minimal&atomic conventional message.
ALWAYS commit ALL your changes and ONLY yours. Batch small changes.
Commit directly to the default branch; do not create a branch unless asked.
ALWAYS push new commits so they are backed up. Pull rebase if push fails.
🤖 Push to GitHub over SSH (`git@github.com:OWNER/REPO.git`): over HTTPS,
pushes that change `.github/workflows` are refused. Do not ask for a wider login.
Try `--no-recurse-submodules` or rm submodule dir if rebase fail.
To "merge" feature branch, make a new branch w/ appended number,
rebase main onto new branch, rebase new branch onto main; keep and
push all feature branch.
NEVER EVER commit ANY absolute path or secret, use env file or
ignored notes files as needed.
NEVER EVER commit any artifacts, large files, or
generated files, unless their tool says to commit them;
use `.gitignore` to ignore them.
🤖 Large or binary files needed by the repo (images, test files) go to
a GitHub release of a public repo; the repo downloads them by link with
a script documented in the repo, e.g. `scripts/fetch_assets.sh` in the notes repo.
If you have a name/ task file, add to commit signature.

Run each command whose description matches the current task.

- `getagentsmd fragile_git_ops.md`: Use for safe Git interactive rebase,
    conflict resolution, commit-message editing, history rewrite, and
    other Git operations that may open an editor or
    require preserving both sides of a change.
