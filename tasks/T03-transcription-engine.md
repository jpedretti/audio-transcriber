# T03 — Transcription Engine (whisper-rs)

**Blocked by:** T01 (independent of T02; can run in parallel)

## Scope

- `src/transcribe.rs`:
  - `WhisperContext::full` load **on CUDA — GPU is required and whisper must always use CUDA for better performance**; build with the whisper-rs `cuda` feature. Fail fast at startup with a clear, actionable error if no CUDA device/driver is available (no CPU fallback).
  - Model resolution (highest precedence first): CLI `--model` flag / UI selection → `WHISPER_MODEL` env → `config.toml` default → auto-download to `models/` on first run if the file is missing.
  - Transcription loop producing timestamped segments; progress callback reporting % from segment position.
  - Cancellation support: check a shared atomic flag between segments and abort.
- Verify current `whisper-rs` version + `cuda` feature requirements against crates.io docs (do not guess).
- Default model: `ggml-base.multilingual` in `models/` (set as the default in `config.toml`).

## Verification

- [ ] `cargo fmt --check` + `cargo clippy -- -D warnings` pass.
- [ ] Manual smoke test: create a small test WAV (e.g., PowerShell `[System.Speech]` TTS or any short audio), transcribe it via a temporary `--input` path in `main.rs`, confirm non-empty text output.
- [ ] Progress callback reports increasing percentages during a run.
- [ ] Cancellation flag actually stops a long transcription mid-run (log line confirming abort).

## Done when

A real audio file transcribes to text with working progress + cancel.