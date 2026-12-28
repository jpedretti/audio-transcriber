# T06 — CLI One-Shot Mode (WAV-Only Input)

**Blocked by:** T03, T04

## Scope

- `main.rs`: `--input <file>` [+ optional `--model <name-or-path>`, `--output-dir <dir>`] bypasses the server and transcribes directly to the 3 output files, then exits with proper exit codes (0 success, non-zero on error). `--model` overrides the `config.toml` default for that run.
- WAV validation shared between CLI and server paths (single function in `config.rs` or `transcribe.rs`): reject non-WAV input with a clear, actionable error message (no FFmpeg, no conversion).
- `--port` / env override respected for the server path.

## Verification

- [ ] `cargo fmt --check` + `cargo clippy -- -D warnings` pass.
- [ ] `cargo run -- --input test.wav` produces `transcription.txt`, `subtitles.srt`, `subtitles.vtt` in the output dir; exit code 0.
- [ ] Missing file → non-zero exit code with readable error (no panic/backtrace dump).
- [ ] Non-WAV input (e.g., `test.mp3` passed to `--input`) → readable error message, non-zero exit code, no panic.

## Done when

Both CLI and server entry paths work from a clean shell.