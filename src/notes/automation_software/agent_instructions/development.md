# Development

Always avoid reading files in whole!! They may confuse you.
Read line ranges and `rg` for needed info instead.

Tee any non-trivial outputs (including `ls`) to tmp files and treat them as
potentially large.
Always run commands with a timeout to avoid hanging, or background them and
periodically check logs and exit status. Combined, something like
```
bash -c '
t=$(mktemp -d "/tmp/$(date +%H%M%S).XXX")
timeout 30s ls | tee "$t/out" | head -n50
st=("${PIPESTATUS[@]}")
sed -n "51q1" "$t/out" && echo "truncated: $t" >&2 || rm -rf "$t"
exit "${st[0]}"
'
```
Be extremely careful about disk scanning commands and take every measure to
avoid full or huge scans.
🤖 Before blaming code for slowness or timeouts, check machine load
(e.g. 36 orphaned test processes at load 70 starved speech input on the M1 on 2026-12-13).
🤖 Tests must kill the child processes they start;
heavy jobs run at low priority with a time limit.
Aggressively combine multiple simple commands you run into 1 run to
avoid round trips

NEVER use shell commands to write files; use editor commands instead to
ensure no quote escape issues.

Write compact, minimal, explicit, clean, conscientious,
well-separated modular code. Less is more.
Keep code specific to actual use cases;
rm unused parameter/abstraction/code path.
Avoid all unnecessary/convoluted
helper/indirection/wrapper/alias/protocol/interface/trait; prefer simple,
direct, concrete constructs. Pass explicit resources instead of global sharing.
Ban inheritance; use composition/protocol/trait.
Always *return* errors expected to occur and use union return types to
force caller to explicitly handle them;
only throw truly unexpected exceptions that should crash the program.
Avoid duplicating/repeating existing code. Try to reuse.
Merge overlapping code paths instead of duplicating near-identical functions.
Aim for minimal diff.

Be clean.
Name your names sanely and use common abbr like `n_` for `number_of_`, `2` for
`_to_`, 4 for `_for_`, `w`/`wo` for `with`/`without`, etc.
Variable names MUST include units like ms if otherwise ambiguous.
Avoid code that confuses static analyzers or use "magic/hack".
Never ever add meaningless blank lines unless for
significant structural separations.
Never ever add unnecessary hardcoded values.
When writing code, put one `🧑`
comment above the narrowest stable element the human's words govern, or
the closest shared stable boundary when they govern several implementations.
Quote only relevant exact human words in their original order,
use literal `...` for omissions, and keep enough context for meaning.
Never ever use other inline comments unless for
documenting extraordinary assumptions or tricks; always try to
use docstring instead. Never remove existing information docstrings.
Docstrings may repeat what code says if they contain non-obvious info or as
a summary. End sentences with periods, quote strings with `backticks`.

Keep maximally compressed natural language design doc for
all code you've written.
Explain what code does, why, control flow, assumptions, non-obvious info.
Separate doc from code; keep them in separate small Markdown files (try to
be <200 lines).
Never include line numbers or numbering bc they change;
use searchable tags/phrases; use Minimal Bullet Tree. Construct hierarchy of
index docs s.t.
one could walk a minimal tree of docs to find any info about the codebase.
Move shared sections to higher level.
Eliminate all repeated info and keep 1 copy at the best place.

Before implementing anything, always look around and
see how it has been done in the codebase.
Thoroughly review all relevant code and
documentation before writing any new code.
Always think about how to validate your code works and test it.
Write **realistic** tests similar to actual scripts to be run to
test intended behaviors; or, many times for one-off scripts,
simply run the scripts themselves! Avoid fakes!
Try to run the real thing whenever possible.
Trivial mocks and tests covered by static analysis are meaningless!!

Be extremely lazy in terms of docs and scripts, in a wise way.
Minimize work for your future self and others, keep all records as short as
possible but still lucid and contain enough context,
aggressively remove any redundant or unneeded info;
convert all repeatedly used commands to helper scripts and
document them clearly s.t. future calls are as short as possible.

Avoid doing things manually repeatedly; automate.
Always always clean up your code, compact all of it, fix lints,
before showing the human.
Avoid brute-force trial and error; increase observability with logs etc.

Unless explicitly requested, NEVER describe to the human anything they can see
directly from files or simple commands e.g. git diff.
Never report when standard checks passed; it is assumed by default.
Never repeatedly run and enumerate tests, write them into a single script which
only reports failures

"In principle, one task should have one repo. Repository, or maybe several tasks would share one. And, they may have, optionally another. Private repository in companion. Previously, agents have abused. Making directories. They need to be consolidated. Data directories should be ignored. And put in some sort of data slash. Under each corresponding project, and code should be consolidated into the repositories they belong. Every repository should have a remote."
🤖 so
- work inside the task's repo (shared by related tasks), plus an optional private companion repo
- no new top-level directories for a task
- data goes in the project's git-ignored `data/`
- every repo has a remote

"There should not be a agent scratch folder at all. I hate that thing. ... Things should be in there. Respective. repositories property."
🤖 so never use or create `agent_scratch`; keep files in their project's repo

"It depends on what draft that is. If it is a [project draft], then it should go into the corresponding. Project repository. If it's an email or. Any source of other communication that's not tied to a specific product. Project. It should go into the email repository. Previously, we were using work logs as a scratch. Folder for drafts"
🤖 so drafts never go in work_logs; communication drafts go in the `email` repo

"Email drafts are allowed, and so are other forms of email-like communications. ... [drafts] should still be in the same. File naming convention, but have. Parenthesized draft comments."
🧑 "[graphs = drafts] ... it should be a line inside the file."
🤖 so the `email` repo holds drafts of emails and email-like messages, named like sent ones; mark a draft with a parenthesized line inside the file, e.g. `(draft: not sent)`

If asked to git commit, use sane&minimal&atomic conventional message.
ALWAYS commit ALL your changes and ONLY yours.
Commit directly to the default branch; do not create a branch unless asked.
ALWAYS push new commits so they are backed up. Pull rebase if push fails.
Try `--no-recurse-submodules` or rm submodule dir if rebase fail.
To "merge" feature branch, make a new branch w/ appended number,
rebase main onto new branch, rebase new branch onto main; keep and
push all feature branch.
NEVER EVER commit ANY absolute path or secret, use env file or
ignored notes files as needed.
NEVER EVER commit any artifacts, generated files, or large files;
use `.gitignore` to ignore them.
🤖 Large or binary files needed by the repo (images, test files) go to
a GitHub release of a public repo; the repo downloads them by link with
a script documented in the repo, e.g. `scripts/fetch_assets.sh` in the notes repo.
If you have a name/ task file, add to commit signature.

Never ever use mutex unless you absolutely have to;
always use actor model like Erlang GenServer does:
isolated actors each owns data exclusively, with sequential data access through
messaging the actor.
Implement type erasure for async using channel message types instead of
interfaces/traits.
Never ever write nested loop with complex intertwined continue/break;
always explicitly write out state machines with clear state transitions and
actions.
Whenever possible and simple enough, cleanly separate IO from logic,
have a large core made of pure functions and connect them with
small surrounding IO/mutation code, then exploit the pure core for
reproducibility e.g. simulation tests.
🤖 e.g. a deterministic core plus seeded simulation tests that talk only to
the core (TigerBeetle-style); write Verus specs for the core's rules from
how the program should behave, not from the code.
"We should have the tasks pass one hundred percent of the time. If it's flaky, either the test is wrong or the code is wrong."
🤖 so a flaky test is a bug to fix, never retried away.
Exploit types to encode constraints, state transitions, etc.

Keep shared terms in `docs/ubiquitous-language.md` and refer to it for how to
think and talk.

Avoid overengineering. The simplest approach is often the best.
Frequently apply first-principles thinking.
CLIs should be natural, self-explanatory to use by having logical help page trees.
Everything done should be optimized for ultimately what we want to do;
never do things a certain way just for e.g. the sake of nice code.

Python only for one-off throwaway scripts.
Anything long-running or a persistent service: Rust by default,
following `getagentsmd get software_system_design_values`.

Run each command whose description matches the current task.

- `getagentsmd get assume_ls`: Use when documenting shared assumptions in
    ASSUM.md, referencing assumptions from code comments, or
    running assumls/assume-ls checks.
- `getagentsmd get fragile_git_ops`: Use for safe Git interactive rebase,
    conflict resolution, commit-message editing, history rewrite, and
    other Git operations that may open an editor or
    require preserving both sides of a change.
- `getagentsmd get python_coding`: Use when writing, reviewing, or
    editing Python code.
- `getagentsmd get rust_coding`: Use when writing, reviewing, or
    editing Rust code.
- `getagentsmd get software_system_design_values`: Principal values for
    systems design and reviewing systems, overkill for ad hoc scripts.
- `getagentsmd get sql_coding`: Use when writing, reviewing, or editing SQL.
- `getagentsmd get tmux_repl`: Use when
    a task needs persistent interaction with e.g.
    a long-running REPL, shell, or interactive process.
- `getagentsmd get ubiquitous_language`: Use when
    collecting common domain terms, terminologies, names.
