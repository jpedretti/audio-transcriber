# T01 — Project Scaffolding

**Blocked by:** nothing (start here)

## Scope

- `Cargo.toml` with deps: `whisper-rs` (with the `cuda` feature — GPU is required), `axum`, `tokio` (rt-multi-thread, macros), `clap`, `serde`, `serde_json`, `toml`, `anyhow`, `tracing`, `tracing-subscriber`, `uuid`.
- `src/main.rs` — clap CLI skeleton with `--input <file>` and `--model <name-or-path>` flags; prints config and exits.
- `config.toml` — shipped defaults file: `model = "ggml-base.multilingual"`, server port, output dir.
- `src/config.rs` — loads `config.toml`, then applies env overrides (`WHISPER_MODEL`, `PORT`, `OUTPUT_DIR`). Model precedence (highest first): CLI `--model` / UI selection → `WHISPER_MODEL` env → `config.toml` default.
- `.gitignore` — `target/`, `models/*.bin` (keep `models/.gitkeep`), generated outputs.
- Stub module declarations (`transcribe`, `subtitles`, `jobs`, `web`) so the crate compiles empty.

## Verification

- [ ] `cargo fmt --check` passes.
- [ ] `cargo clippy -- -D warnings` passes.
- [ ] `cargo run -- --help` prints CLI help without panicking.
- [ ] Unit test: config defaults + env override (`cargo test`).

## Done when

`cargo test` is green and the binary runs.