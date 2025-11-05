# Guitar Hero X-Plorer HID Shim (macOS, Rust)

A user-space HID shim that makes the wired X-Plorer guitar (VID 0x1430, PID 0x4748) appear as a standard gamepad to macOS apps (e.g., Clone Hero). Implemented in Rust using CoreFoundation/IOKit FFI. No kexts and no SIP changes.

## Build & Run
- Requirements: Rust toolchain (`rustup`, `cargo`), macOS (IOKit/CoreFoundation are built-in).
- Build: `make build` or `cargo build --manifest-path macos/hid-shim/Cargo.toml`
- Run (log raw reports): `make run` or `cargo run --manifest-path macos/hid-shim/Cargo.toml -- --log`
- Select device: `cargo run --manifest-path macos/hid-shim/Cargo.toml -- --device-index 0`
- Tests: `make test`

## Manual Testing
- Connect the X-Plorer: Plug the wired X-Plorer guitar via USB.
- Start the shim: `make run` (adds a virtual gamepad and logs raw reports).
- Generate input: Press frets/strum/tilt; confirm raw bytes print in the terminal.
- Verify virtual device exists:
  - `ioreg -r -n IOHIDUserDevice -l | grep -A3 -E 'X-Plorer Virtual Gamepad|VendorID|ProductID'`
  - Or: `hidutil list | grep -A3 'X-Plorer Virtual Gamepad'`
- Confirm in target app: Open Clone Hero → Settings → Controls → Assign, then test frets/strum.
- Multiple guitars: Use `--device-index N` to select among detected X-Plorers.

Notes
- Current mapping is placeholder: The virtual device enumerates, but inputs are neutral until `translate_report()` is implemented. Use terminal logs to validate capture for now.
- If you see no raw logs, ensure the device VID/PID matches the constants in `macos/hid-shim/src/main.rs` (some variants differ). Adjust `XPLORER_VENDOR_ID`/`XPLORER_PRODUCT_ID` and rebuild if needed.
- On some systems you may need to grant the terminal app Input Monitoring in System Settings → Privacy & Security → Input Monitoring to allow HID reading.

## Project Structure
- `macos/hid-shim/`: Rust crate for the shim (device discovery, virtual HID, translation).
- `docs/`: Design notes and setup (optional, add as needed).
- `scripts/`: Utility scripts (CI, packaging, launchd examples).
- `assets/`: Images/diagrams.

## How It Works
- Discover X-Plorer by VID/PID via `IOHIDManager`.
- Create a virtual `IOHIDUserDevice` as a standard gamepad (16 buttons, hat, X/Y/Z/Rz).
- Translate guitar reports to the gamepad report and forward.

## TODOS (Current Focus)
- Map raw → virtual gamepad in `translate_report()`; add fixtures and tests.
- Keep per-device context; handle detach/reattach.
- Finalize Vendor/Product IDs and confirm HID descriptor with target apps.
- Add verbosity levels and profile flags; improve logging.
- Add macOS CI (fmt, clippy, tests) and a release artifact.

See `TODO.md` for the full list and status.
