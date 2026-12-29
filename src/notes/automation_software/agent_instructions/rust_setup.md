(authored by agents)

First-time setup of a Rust project, for small and fast builds.

Put this in the root `Cargo.toml`.
Debuggers show less, and backtraces keep file and line only for our own code, not for dependencies.

```toml
[profile.dev]
debug = "line-tables-only"

[profile.dev.package."*"]
debug = false
```

Build only the outputs somebody uses: no spare `cdylib`, no heavy library in `build.rs`.

Rust build slow, stuck or failing on our machines? Look up the symptom: <https://github.com/SichangHe/seamless_rust_setup/blob/main/docs/problems.md>

## Verus

Agents that wait long for each check work slowly or stop checking. So the first agent finds the fastest commands in the real project, and writes into the project's notes exactly what to run, so that no other agent has to find out: the Verus version, the command while working, the command before committing, and how long each takes.

- Only if repeated runs check the Verus library `vstd` again: set `export VERUS_Z3_PATH=VERUS_FOLDER/z3` in every script and shell, always to the same path: 1 run without it spoils the saved results. Without it, Cargo may think that something changed. In an almost empty project, `cargo verus verify` after an edit took 1 second with it, and without it 2.5 minutes even with no edit.
- NEVER check dependencies, only our own code: use `cargo verus focus`, not `cargo verus verify`.
- While working, check only what changed: 1 function with `--verify-only-module M --verify-function F`.
- Before committing, check all our crates: `cargo verus focus --workspace`.
- Look for the line `verification results`. No such line and exit code 0 means that nothing changed since the last check. "Got too many empty lines!" means that Z3 crashed and nothing was checked: the Z3 that comes with Verus needs glibc 2.38, so on older systems use the same Z3 version from the Python package `z3-solver`.
- Keep verified code in small crates with few dependencies, split into modules, which Verus checks in parallel. Set `--num-threads` on shared machines.
- When a check gets slow, find the cause with `--time-expanded`. Split long proofs into lemmas and hide definitions with `opaque`, instead of raising `--rlimit`.

## Resource usage

Rust and Verus are both resource hungry, and by default each uses all CPU cores. Limit them on shared machines, and write what the project really takes into its `resource_usage.md`.

- Rust: `cargo build -j N` limits the CPU cores. The compiler took about 0.75 GB at its peak for 1 edit in each of 2 of our larger projects, and Cargo runs several compilers at once.
- Verus: `--num-threads N` limits how many copies of the solver Z3 run at once. A hard proof can make Z3 take an insane amount of memory, so always set a memory and a time limit.
  - Checking all of `vstd`, 2368 proofs, took 1.4 GB, 195 CPU seconds and 1 minute with 8 threads. Z3 needed only 0.3 GB of that.
