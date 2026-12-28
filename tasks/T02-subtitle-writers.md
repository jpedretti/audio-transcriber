# T02 — SRT + VTT Writers

**Blocked by:** T01

## Scope

- `src/subtitles.rs` — pure functions converting whisper segments (start/end offsets, text) into:
  - SRT format: `00:00:00,000 --> 00:00:00,000`
  - WebVTT format: `00:00:00.000 --> 00:00:00.000` (with `WEBVTT` header)
- Timestamp formatting helpers (hours:minutes:seconds,milliseconds) shared by both writers.
- Plain-text transcript assembly from segments.

## Verification

- [ ] `cargo fmt --check` passes.
- [ ] `cargo clippy -- -D warnings` passes.
- [ ] Unit tests in `subtitles.rs`:
  - SRT output matches expected string for fixed timestamps (incl. hour rollover, ms padding).
  - VTT output starts with `WEBVTT` and uses `.` separators.
  - Empty segment list produces valid empty files.
- [ ] `cargo test` passes.

## Done when

Writers are unit-tested without loading any model (pure functions over timestamps).