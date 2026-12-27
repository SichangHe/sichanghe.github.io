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

## Verus

Agents that wait long for each check work slowly or stop checking. So the first agent finds the fastest commands in the real project, and writes into the project's notes exactly what to run, so that no other agent has to find out: the Verus version, the command while working, the command before committing, and how long each takes.

- While working, check only what changed: 1 function with `--verify-only-module M --verify-function F`. Compare calling `verus` directly on the crate with `cargo verus focus`, which skips the proofs of dependencies: in an almost empty project, they took 1 and 20 seconds.
- Before committing, run `cargo verus verify`: it checks everything, dependencies included. On Oak it took 2.5 minutes even with nothing changed, because it proved the Verus library `vstd` again.
- Keep verified code in small crates with few dependencies, split into modules: Cargo skips unchanged crates, and Verus checks modules in parallel. Set `--num-threads` on shared machines.
- When a check gets slow, find the cause with `--time-expanded`. Split long proofs into lemmas and hide definitions with `opaque`, instead of raising `--rlimit`.
