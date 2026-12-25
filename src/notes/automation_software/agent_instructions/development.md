# Development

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
🤖 Tests must kill the child processes they start.

Always always clean up your code, compact all of it, fix lints,
before showing the human.
Avoid brute-force trial and error; increase observability with logs etc.

Unless explicitly requested, NEVER describe to the human anything they can see
directly from files or simple commands e.g. git diff.
Never report when standard checks passed; it is assumed by default.
Never repeatedly run and enumerate tests, write them into a single script which
only reports failures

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
🤖 Tests pass 100% of the time: a flaky test means the test or the code is wrong; fix it, never retry it away.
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
following `getagentsmd software_system_design_values.md`.

Run each command whose description matches the current task.

- `getagentsmd assume_ls.md`: Use when documenting shared assumptions in
    ASSUM.md, referencing assumptions from code comments, or
    running assumls/assume-ls checks.
- `getagentsmd python_coding.md`: Use when writing, reviewing, or
    editing Python code.
- `getagentsmd rust_coding.md`: Use when writing, reviewing, or
    editing Rust code.
- `getagentsmd software_system_design_values.md`: Principal values for
    systems design and reviewing systems, overkill for ad hoc scripts.
- `getagentsmd sql_coding.md`: Use when writing, reviewing, or editing SQL.
- `getagentsmd tmux_repl.md`: Use when
    a task needs persistent interaction with e.g.
    a long-running REPL, shell, or interactive process.
- `getagentsmd ubiquitous_language.md`: Use when
    collecting common domain terms, terminologies, names.
