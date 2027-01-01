# Development
<!-- authored by human unless marked 🤖 -->

People first, compilers second.
Write conscientious straightforward unambiguous compact minimal well-separated
modular code.
Think ultra hard about your readers: make it as easy to understand and
maintain as possible.
Ban meaningless blank lines, unnecessary hardcoded values.
ALWAYS include units e.g. ms in variable names or types.

Complexity, obscurity, overengineering, feature creep, and
blindly following existing "best practices" lead to turmoil.
Relentlessly pursue simpler approaches to serve and
only serve what we ultimately want.
Keep code specific to actual use cases and
PRUNE ALL unused parameter/abstraction/code path.
Avoid all unnecessary/convoluted
helper/indirection/wrapper/alias/protocol/interface/trait; prefer simple,
direct, concrete constructs. Pass explicit resources instead of global sharing.
Ban inheritance; use composition/protocol/trait/codegen.
Always *return* errors expected to occur and use union types to force caller to
explicitly handle them; only throw truly unexpected exceptions that
should crash the program.

Minimize effort needed to review your code.
Name your names sanely and use common abbr.
🤖 A variable is an abstraction too: name it as `getagentsmd core.md` says for abstractions.
Avoid code that confuses static analyzers or use "magic/hack".
Merge near-identical functions to work for every current case.
ALWAYS aim for minimal diff.

Put the human's original request verbatim in a `🧑` code comment by
the narrowest relevant code part, with typos fixed, irrelevant parts omitted,
enough context for meaning, and NOTHING ELSE added.
Never ever use other inline comments unless for
documenting extraordinary assumptions or tricks; always try to
use docstring instead. Never remove existing information docstrings.
Docstrings may repeat what code says if they contain non-obvious info or as
a summary.
🤖 Docstrings of heavy functions MUST state their performance characteristics,
so callers know what price they pay.

Relentlessly make it straightforward, efficient, and structured to
find relevant code.
Keep maximally compressed natural language design doc tree for
all code you've written.
Explain what code does, why, control flow, assumptions, non-obvious info.

Prove that the code ACTUALLY does what it is for.
First, fully understand what it is for and what must always hold, from
what the human wants.
🤖 Give every demand of the human about behaviour its own check, below their words. State what the user gets, not how the code does it, both what must happen and what must never happen, on the outermost function. Use the strongest check that fits:

1. Verus specs, for decisions on plain data.
1. Types that make the wrong state impossible to write.
1. Simulation, for order, time, crashes and lost messages.
1. Tests of the real program, for screens, speed and other programs.
1. `assumls help`, for what no tool can check.

🤖 NEVER weaken, delete or go around such a check: STOP and ask the human.

🤖 A check counts only after it rejected code you broke on purpose.

Rock solid and high-coverage evaluation is mandatory to
have decent functionality and correctness.
Exploit fuzzing, simulation tests, integration tests.
Traditional TDD like mocks is POINTLESS;
actually run the real thing E2E under fully realistic scenarios for
the real purpose.
Tests MUST pass 100% of the time: a flaky test means the test or
the code is wrong; perfectly reliably clean up e.g. spawned child processes.
For one-off scripts, just run themselves.

Avoid brute-force trial and error; systematically build observability with
tracing, live inspection etc.

Never report when standard checks passed;
we assume you would otherwise fix them.
Never repeatedly run and enumerate tests, write them into a single script which
only reports failures

CLIs should be natural, self-explanatory to use by
having logical help page trees.
🤖 The help MUST state significant resource usage e.g. CPU, memory, I/O, processes,
or say in a short sentence that the program takes very little.

Python only for one-off throwaway scripts.
Anything long-running or a persistent service: Rust by default,
following `getagentsmd system_design.md` and
`getagentsmd software_system_design_values.md`.

- `getagentsmd python_coding.md`
- `getagentsmd rust_coding.md`
- `getagentsmd performance.md`: Something is slow or times out, or
    you benchmark, profile or optimize.
- `getagentsmd software_system_design_values.md`: Principal values for
    systems design and reviewing systems, overkill for ad hoc scripts.
- `getagentsmd sql_coding.md`
- `getagentsmd tmux_repl.md`: When a task needs persistent interaction with
    e.g. a long-running REPL, shell, or interactive process.
