# Audio Transcriber — Project Plan

A standalone Rust application that transcribes audio files using Whisper (via `whisper-rs` bindings to whisper.cpp) and produces **Text + SRT + VTT** outputs, exposed through a dark-theme **Web UI** (mirroring the style of the existing Python YouTube Metadata Generator at `C:\Users\jpedr\Test`).

## Goals

1. Transcribe **WAV-only** audio input. No conversion step, no FFmpeg dependency.
2. Output three artifacts per job: `transcription.txt`, `subtitles.srt`, `subtitles.vtt`.
3. Progress tracking in the browser while transcription runs.
4. Fully independent from the Python repo — no shared code or configuration.

**Hardware requirement:** an NVIDIA GPU is **required** — Whisper always runs on CUDA for better performance. There is no CPU fallback path.

## Non-Goals

- Video input (audio only; users pass an audio file).
- Non-WAV audio formats (MP3, M4A, OGG, etc.) — no FFmpeg, no conversion; users supply WAV.
- LLM-based features (descriptions, titles, tags, key moments, Shorts).
- Speaker diarization or translation.

## Architecture

```
┌──────────────────────────────────────────────────────┐
│                    main.rs                         │
│   clap CLI flags → start web server (default)      │
│   or one-shot transcription (--input file)          │
└──────────────────────────────────────────────────────┘
        │                          │
        ▼                          ▼
┌───────────────┐          ┌────────────────────┐
│   config.rs   │          │     web/mod.rs    │
│ model path,   │          │ axum routes,      │
│ port, output  │          │ multipart upload   │
│ dir (env)     │          └────────┬───────────┘
└───────────────┘                   │ tokio::spawn_blocking
                                    ▼
                          ┌────────────────────┐
                          │      jobs.rs      │
                          │ id → status/      │
                          │ progress/result   │
                          └────────┬───────────┘
                                   ▼
                          ┌────────────────────┐
                          │   transcribe.rs   │
                          │ WhisperContext,   │
                          │ full-model load,  │
                          │ progress callback │
                          └────────┬───────────┘
                                   ▼
                          ┌────────────────────┐
                          │  subtitles.rs     │
                          │ SRT + VTT writers │
                          └────────────────────┘
```

### Module layout

```
audio-transcriber/
├── Cargo.toml                 # deps: whisper-rs, axum, tokio, tracing, tracing-subscriber,
│                              #       serde, serde_json, anyhow, clap
├── config.toml                # shipped defaults: model, server port, output dir
├── models/                    # ggml models live here (gitignored); default: ggml-base.multilingual
├── src/
│   ├── main.rs                # CLI args (clap: --input, --model) → start server or one-shot run
│   ├── config.rs              # loads config.toml + env overrides (model, port, output dir)
│   ├── transcribe.rs           # WhisperContext / FullModel load, transcription loop, progress %
│   ├── subtitles.rs            # SRT + VTT writers from whisper segment timestamps
│   ├── jobs.rs                # in-memory job registry: id → status / progress / result paths
│   └── web/
│       └── mod.rs             # axum routes, multipart upload, static asset serving
├── static/                    # index.html, style.css, app.js (dark theme, embedded via include_str!)
├── .gitignore                 # target/, models/*.bin, generated outputs
└── README.md
```

### Web endpoints (mirroring the Python project's patterns)

| Method | Endpoint                        | Description                                |
|--------|---------------------------------|--------------------------------------------|
| GET    | `/`                            | Serve the UI (embedded static assets)      |
| GET    | `/api/models`                   | List available model files in `models/` for the UI dropdown |
| POST   | `/api/transcribe`               | Multipart WAV upload (+ optional `model` field) → starts a job; non-WAV rejected with 400 |
| GET    | `/api/status?id=<job_id>`       | Poll job state: queued/running/done/error + progress % |
| POST   | `/api/cancel`                  | Cancel a running job                       |
| GET    | `/api/download/<job_id>/<file>`| Download `transcription.txt`, `.srt`, `.vtt` |

The `/api/status` endpoint follows the same contract pattern as the Python project's `/status` endpoint (see `C:\Users\jpedr\Test\test_status_endpoint.py`) so the frontend polling logic is familiar.

## Key design decisions

### 1. STT engine: whisper-rs (CUDA required)
- `whisper-rs` wraps whisper.cpp via FFI. **GPU is required**: build with the `cuda` feature enabled and always run inference on CUDA for better performance. At startup, verify a CUDA device is available and fail with a clear, actionable error if none is found.
- Default model: `ggml-base.multilingual` (good quality/size tradeoff), declared as the `model` default in `config.toml`.
- Model selection (highest precedence first): CLI `--model` flag or UI dropdown → `WHISPER_MODEL` env var → `config.toml` default. If the selected model file is missing from `models/`, auto-download on first run.

### 2. WAV-only input (FFmpeg not required)
whisper.cpp reads WAV files natively via its built-in reader, so **FFmpeg is not required at all**. Input is restricted to WAV: both the web upload path and the CLI `--input` path validate the file (extension and/or RIFF header) and reject anything else with a clear, actionable error. If users have other formats, they must convert to WAV beforehand (e.g., with any external tool) — this project does not perform conversion.

### 3. Job pipeline
- Uploads arrive via multipart; the file is saved to a temp location, then processed on a `tokio::spawn_blocking` worker (whisper-rs is synchronous/CPU-bound).
- Jobs are registered in `jobs.rs` with an id (uuid or timestamp-based), status enum (`Queued`, `Running`, `Done`, `Error`, `Cancelled`), and a progress percentage derived from whisper segment count.
- A global semaphore caps concurrent transcriptions to avoid GPU/CPU thrashing.

### 4. Output format
Each job writes to `%USERPROFILE%\Audio Transcriber\generated\<job_id>\`:
- `transcription.txt` — plain text transcript
- `subtitles.srt` — SRT timestamps: `00:00:00,000 --> 00:00:00,000`
- `subtitles.vtt` — WebVTT timestamps: `00:00:00.000 --> 00:00:00.000`

SRT/VTT writers are pure functions over whisper segments (start/end offsets) — unit-testable without loading a model.

### 5. Web UI
Dark theme consistent with the Python project (`youtube/ui/static/`). Single page: file drop zone + model dropdown (populated from `/api/models`) → progress bar (polls `/api/status`) → download links for the three outputs. Assets embedded at compile time with `include_str!`/`include_bytes!` so the binary has zero runtime file dependencies.

## Dependencies (Cargo.toml)

| Crate     | Purpose                        |
|-----------|--------------------------------|
| whisper-rs| Whisper STT (whisper.cpp FFI), built with the `cuda` feature |
| axum      | Web server + routes            |
| tokio     | Async runtime (rt multi-thread)|
| clap      | CLI flags (`--input`, `--model`) |
| serde / serde_json | Job status serialization |
| toml      | Parsing `config.toml` defaults |
| tracing / tracing-subscriber | Structured logging |
| anyhow    | Error handling                 |
| uuid      | Job ids                       |

Whisper-rs is built with the `cuda` feature enabled (required — GPU must be used). The `download-model` feature flag, if used, to be verified against current crate docs at implementation time.

## Windows build notes

- MSVC toolchain required (`rustup` default on Windows).
- NVIDIA GPU + CUDA toolkit required to build (whisper-rs `cuda` feature); NVIDIA drivers required at runtime for CUDA inference.
- Build: `cargo build --release` → `target\release\audio-transcriber.exe`.
- Optional `build_exe.ps1` later, mirroring the Python project's PyInstaller script.

## Verification strategy

Once implemented, all of the following must pass:
1. `cargo fmt --check`
2. `cargo clippy -- -D warnings`
3. `cargo test` (unit tests for SRT/VTT writers, config defaults, job registry)
4. End-to-end run with a real audio file: upload via UI, verify all three output files exist with correct timestamp formats.

## Implementation order

Executed as individual task files in `tasks/`, performed in sequence. Each task file contains its scope, deliverables, and verification checklist; complete them in order below.

| # | Task | Depends on | File |
|---|------|-----------|------|
| 1 | Project scaffolding (Cargo.toml, config, main, .gitignore) | — | [tasks/T01-scaffolding.md](tasks/T01-scaffolding.md) |
| 2 | SRT + VTT subtitle writers (pure functions + unit tests) | T01 | [tasks/T02-subtitle-writers.md](tasks/T02-subtitle-writers.md) |
| 3 | Transcription engine (whisper-rs load, progress, cancel) | T01 | [tasks/T03-transcription-engine.md](tasks/T03-transcription-engine.md) |
| 4 | Job registry (state machine, semaphore, spawn_blocking bridge) | T01 | [tasks/T04-job-registry.md](tasks/T04-job-registry.md) |
| 5 | Axum web server (routes, multipart upload with WAV validation, model listing) | T02, T03, T04 | [tasks/T05-web-server.md](tasks/T05-web-server.md) |
| 6 | CLI one-shot mode with WAV validation | T03, T04 | [tasks/T06-cli-oneshot.md](tasks/T06-cli-oneshot.md) |
| 7 | Dark-theme web UI (embedded static assets) | T05 | [tasks/T07-web-ui.md](tasks/T07-web-ui.md) |
| 8 | Final verification pass + README | T05, T06, T07 | [tasks/T08-final-verification-readme.md](tasks/T08-final-verification-readme.md) |

Dependency graph:

```
T01 ──┬── T02 ──┐
      ├── T03 ──┼── T05 ── T07 ──┐
      │          ├── T06          ├── T08
      └── T04 ──┘                │
```

T02/T03/T04 are independent of each other and can be worked in parallel once T01 is done. Every task must pass its own verification checklist before the next task starts.

## Open items (deferred to implementation)

- Exact whisper-rs feature flags and model download mechanism.
- Concurrency limit value (default: 1 — transcription is GPU-bound).