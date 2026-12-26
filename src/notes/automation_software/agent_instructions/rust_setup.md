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
