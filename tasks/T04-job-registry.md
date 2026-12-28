# T04 — Job Registry

**Blocked by:** T01 (independent of T02/T03; can run in parallel)

## Scope

- `src/jobs.rs` — in-memory registry:
  - `JobId` (uuid v4) → `JobState` enum: `Queued`, `Running{progress: f32}`, `Done{result paths}`, `Error{message}`, `Cancelled`.
  - `Arc<RwLock<HashMap>>` (or sharded equivalent) store; insert/get/update/cancel APIs.
  - `tokio::sync::Semaphore` capping concurrent transcriptions (default limit 1, configurable via env).
  - Per-job output dir: `%USERPROFILE%\Audio Transcriber\generated\<job_id>\`.
  - Worker spawn helper that bridges into `transcribe.rs` on `spawn_blocking`.

## Verification

- [ ] `cargo fmt --check` + `cargo clippy -- -D warnings` pass.
- [ ] Unit tests:
  - Insert → get returns correct state; unknown id returns `None`.
  - State transitions Queued → Running → Done round-trip correctly.
  - Semaphore limits concurrent workers (spawn N+1 tasks with limit 1; assert only one runs at a time via test flag).
- [ ] `cargo test` passes.

## Done when

Registry is fully unit-tested with no async runtime surprises (all tests pass under `cargo test`).