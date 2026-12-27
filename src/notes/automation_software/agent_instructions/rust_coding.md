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
- Use plain loops over iterator chains e.g. `map` and `collect`
- Box/hide deeply-nested types e.g. `warp` routes
- Test without `--release` by default

---

## 🤖 Verus

"0 errors" only means that the code meets the spec you wrote, assuming everything you told Verus to trust. Agents chase "0 errors" and end up with specs that promise little. Your goal is a spec that rejects every bug that matters.

### Spec

- Write the spec before the proof, from what the human wants, in terms the program's user would recognize. NEVER weaken it to make the proof pass: fix the code, or tell the human what cannot be promised.
- Say everything: what each result means, exactly when each error is returned, what changes, and what stays the same.
- For what must hold over time, write a state machine: prove that the invariant holds at the start and after every step, and that the real code takes only those steps.
- Verify the code that ships, never a copy or model of it alone. Keep the logic free of I/O so that Verus can check it.

### What Verus does not check

- `assume` and `admit` skip the proof: NEVER leave one in finished code.
- `external_body` and `assume_specification` are believed without proof. Use them only for I/O and outside libraries, keep them tiny, give the reason at each, and test each for real. `verus --no-cheating` reports all of these.
- Plain Rust can call a verified function without meeting its `requires`, and Verus stays silent. Where plain Rust calls in, rule out bad inputs with types or check them at runtime.

### Test the spec

- For each promise, break the code on purpose. If Verus still accepts it, the spec has a hole.
- A `requires` that nothing can satisfy makes any `ensures` pass. Call the function from verified code with a realistic input.
- For important code, have a new agent try to write wrong code that Verus accepts.
- When you report what is proven, name what is not.

### When a proof fails

- First find out which is wrong: the code, the spec, or only a missing proof step. Narrow it down with `assert` and `--expand-errors`.
- Split a slow or unstable proof into small lemmas instead of raising `--rlimit`.
- Names in `vstd` change between releases: look them up in the source of the installed version, never from memory.
- While working, check one part with `--verify-function` or `cargo verus focus`; before finishing, run `cargo verus verify` on everything.
