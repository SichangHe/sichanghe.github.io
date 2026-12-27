<!-- authored by human unless marked 🤖 -->

Pass clippy, cargo fmt.

NEVER EVER `.unwrap`; `.expect` ONLY EVER when it should crash.

Relentlessly pursue faster compilation. Try to use as few dependencies as possible.
Extract and vendor relevant code as suitable if only need a small subset of
a dependency.

Avoid complex types.
Strongly prefer enum over trait, especially avoid async generics.
Use things like `tokio_gen_server` as suitable, instead of trait objects.
When suitable, use find-replace scripts to duplicate code instead of
overcomplicated generics if there are only a few cases.
Box things if that removes overly complex lifetime and
no profiling shows it's a bottleneck.

🤖 Oversized build folders are our main Rust problem, then slow first builds.
Follow these in new code. In existing projects, fix only the expensive spots you measured.

- 🤖 Starting a new crate, or a crate's build is too slow or large: `getagentsmd rust_setup.md`.
- 🤖 Before adding a dependency, check with `cargo tree` what it brings in.
    Turn off default features you do not use.
    Prefer a library and version our other projects already use.
- 🤖 Vendor a library when that removes other dependencies;
    trimming only its unused functions saves little.
- 🤖 Avoid macros that pull a large library into the compiler, such as `sqlx::query!`.
    `clap` derives are fine; `serde` derives are cheap for tens of types, not for hundreds.
- 🤖 In code that is repeated many times, prefer plain loops over iterator chains such as `map` and `collect`:
    each closure compiles its own copies of library code.
- 🤖 Box or otherwise hide types that a library nests deeply, such as `warp` routes.
- 🤖 Run tests without `--release`, except for benchmarks and long computations.
