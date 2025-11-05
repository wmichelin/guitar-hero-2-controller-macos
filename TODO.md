# TODOs

- Map raw X-Plorer report → virtual gamepad
  - Capture bytes for: all frets, strum up/down, start/back/select, whammy (min/mid/max), tilt (min/max)
  - Implement bit/byte mapping in `translate_report()` and add unit tests with fixtures
- Per-device context
  - Store buffers and state per device instead of leaking input buffer
  - Handle device removal and re-attach gracefully
- Descriptor and identity
  - Finalize Vendor/Product IDs (avoid placeholders); document rationale in `docs/`
  - Reconfirm HID descriptor with target games (hat + 16 buttons + axes)
- Logging & CLI
  - Add `--verbose` levels and hex dump toggle
  - Add `--gamepad` profile flag for alternate mappings if needed
- Packaging & startup
  - Add `cargo build --release` notes and `make package`
  - Optional per-user launchd agent for auto-start; include sample plist in `scripts/`
- CI
  - macOS job: `cargo fmt --check`, `clippy -D warnings`, `test`
  - Archive release artifact for manual install
