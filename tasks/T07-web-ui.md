# T07 — Dark-Theme Web UI

**Blocked by:** T05 (API must exist to test against)

## Scope

- `static/index.html`, `static/style.css`, `static/app.js` — dark theme mirroring the Python project at `C:\Users\jpedr\Test\youtube\ui\static\` (read its styles for consistency first).
- Single page: drag-and-drop / file picker (`.wav` only — set `accept=".wav,audio/wav"` on the input and validate/communicate in the drop handler) → model dropdown (populated from `/api/models`, pre-selected with the `config.toml` default) → upload → polling progress bar (`/api/status`) → 3 download links.
- Cancel button wired to `/api/cancel`.
- Embed assets at compile time with `include_str!` / `include_bytes!` (zero runtime file deps).
- Error states surfaced in UI (upload failure, job error message).

## Verification

- [ ] `cargo fmt --check` + `cargo clippy -- -D warnings` pass.
- [ ] Manual: open browser → drop a WAV file → progress bar advances → all 3 download links appear and each downloaded file is valid.
- [ ] Error path: drop/upload a non-WAV file (e.g., MP3) → readable error in UI (not a hung spinner).
- [ ] Visual check against the Python project's UI for theme consistency.

## Done when

UI is usable end-to-end in a browser with the real pipeline.