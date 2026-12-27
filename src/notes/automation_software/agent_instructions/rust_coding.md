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
