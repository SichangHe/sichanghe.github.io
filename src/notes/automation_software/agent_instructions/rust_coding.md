<!-- authored by human unless marked 🤖 -->

Pass clippy, cargo fmt.

NEVER EVER `.unwrap`; `.expect` ONLY EVER when it should crash.

Avoid complex types.
Strongly prefer enum over trait, especially avoid async generics.
Use things like `tokio_gen_server` as suitable, instead of trait objects.
When suitable, use find-replace scripts or codegen to duplicate code instead of
overcomplicated generics if there are only a few cases.
Box things if that removes overly complex lifetime and
no profiling shows it's a bottleneck.

---

Our main Rust problems are huge build folders and slow compilation.
Relentlessly pursue both; squeeze every drop of improvement.
Measure in the real project, and skip only if hurts. Techniques:

- Set up new crates per `getagentsmd rust_setup.md`
- Minimize dependencies; extract and vendor only the relevant code
- Turn off unused features
- Share library + version with all our other projects
- Replace monomorphization with shared functions that take `dyn`
- Avoid procedural macros and prefer codegen
  🤖 [`cargo macro2code`](https://github.com/SichangHe/seamless_rust_setup/blob/main/macro2code/README.md)
  saves the code that macros generate, so builds do not run the macros.
  Use it where `cargo tree` shows that `syn` then disappears,
  most likely in small new projects
- Use plain loops over iterator chains e.g. `map` and `collect`
- Box/hide deeply-nested types e.g. `warp` routes
- Test without `--release` by default

---

## 🤖 Verus

A proof is worth only what its spec says and what it assumes. So "0 errors" is not the goal. Answer these 3 questions before you prove anything, and report the answers together with the proof:

- What do you want? Say it in terms the program's user would recognize: what each result means, when each error is returned, what changes, and what stays the same.
- What do you assume? Every `requires`, `external_body` and `assume_specification` is an assumption about callers, the system or outside code. Keep them few, say why each one holds, and test it for real. Verus does not check plain Rust callers against `requires`: there, rule out bad inputs with types or at runtime.
- How do you express both? Find the simplest model in which the wish is obvious, such as a sequence or a map, or a state machine with an invariant for what must hold over time. Then break the code on purpose: if Verus still accepts it, the spec does not say what you want.

Write the code so that it is easy to verify, together with its spec, instead of proving finished code:

- Keep the logic in small functions on plain data, with a thin layer of I/O around it.
- When a proof gets hard, first look for simpler code or a simpler model. NEVER weaken the spec or add an assumption to make a proof pass.

To check quickly, run the commands that the project's notes give. If there are none, set them up per `getagentsmd rust_setup.md`.
