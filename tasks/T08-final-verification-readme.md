# T08 — Final Verification Pass + README

**Blocked by:** T05, T06, T07

## Scope

- Full verification sweep (the project's PLAN.md verification strategy):
  1. `cargo fmt --check`
  2. `cargo clippy -- -D warnings`
  3. `cargo test`
  4. End-to-end: upload via UI with a real audio file; verify all 3 outputs with correct timestamp formats.
- `README.md`: build instructions (MSVC toolchain + CUDA toolkit, `cargo build --release`), **GPU requirement (NVIDIA GPU required; whisper always uses CUDA)**, **WAV-only input (FFmpeg not required — no conversion step; users must supply WAV files)**, model setup/download + `config.toml` default and UI/CLI model selection, usage (web + CLI), output locations.
- `.gitignore` review (target/, models/*.bin, generated outputs).
- Resolve PLAN.md "Open items" that are now decided; strike them from the open list.

## Verification

- [ ] All 4 verification commands above pass cleanly (paste outputs into the PR/commit if useful).
- [ ] README instructions followed from scratch on a clean shell reproduce a successful transcription.
- [ ] No leftover TODO/unimplemented!/panic paths in shipped code (`cargo clippy` covers most; grep for `todo!`/`unimplemented!`).

## Done when

Release build works, README is accurate, and the whole verification suite is green.