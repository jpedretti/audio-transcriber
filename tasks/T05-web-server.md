# T05 — Axum Web Server

**Blocked by:** T02, T03, T04

## Scope

- `src/web/mod.rs` — axum routes:
  - `GET /` — serve UI (from T07 assets; stub placeholder until then).
  - `GET /api/models` — list available model files in `models/` for the UI dropdown.
  - `POST /api/transcribe` — multipart WAV upload (+ optional `model` form field) → validate WAV → save to temp → spawn job, return `{id}`.
  - `GET /api/status?id=<job_id>` — poll: state + progress % (mirror the Python project's status contract shape).
  - `POST /api/cancel` — cancel a running job.
  - `GET /api/download/<job_id>/<file>` — serve `transcription.txt`, `subtitles.srt`, `subtitles.vtt` with correct content types.
- Wire full pipeline: upload → job → transcribe → write 3 output files to the job's generated dir.
- WAV-only validation on upload (extension and/or RIFF header check); reject non-WAV with a clear 400 error body. No FFmpeg anywhere.
- `tracing-subscriber` init in `main.rs`.

## Verification

- [ ] `cargo fmt --check` + `cargo clippy -- -D warnings` pass.
- [ ] Manual end-to-end: `cargo run` → curl a short audio file to `/api/transcribe` → poll `/api/status` until done → download all 3 files; verify SRT timestamps use commas and VTT uses dots + `WEBVTT` header.
- [ ] Cancel path: start a long job, POST cancel, confirm status becomes `Cancelled`.
- [ ] Unknown job id on `/api/status` returns a clean 404/JSON error, not a panic.
- [ ] Non-WAV upload (e.g., an MP3 renamed to .wav, or a real MP3) → 400 with readable error, not a panic.

## Done when

Full HTTP pipeline works via curl/Postman with a real audio file.