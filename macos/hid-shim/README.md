# macOS HID Shim (User-space, Rust)

Reads raw input reports from the X-Plorer controller (VID 0x1430, PID 0x4748) and exposes a virtual HID gamepad using `IOHIDUserDevice`. Pure user space; no kexts or SIP changes.

## Build

- Requirements: Rust toolchain (`rustup`, `cargo`) and macOS frameworks (CoreFoundation, IOKit; built-in).
- Build:

```
make build
# or
cargo build --manifest-path macos/hid-shim/Cargo.toml
```

## Run

- Basic (log raw reports):

```
make run
# or
cargo run --manifest-path macos/hid-shim/Cargo.toml -- --log
```

- Select a specific device when multiple are connected:

```
cargo run --manifest-path macos/hid-shim/Cargo.toml -- --device-index 0
```

Press Ctrl+C to quit.

## Mapping Notes

The current implementation includes a placeholder translator. First, run with `--log` and strum/fret to capture raw bytes. Then map bits/bytes to:
- Buttons 1–5: fret buttons
- Hat: strum up/down/left/right (or D-pad)
- Z: whammy (0–255)
- Rz: tilt (0–255)

Update `translate_report()` in `macos/hid-shim/src/main.rs` once the raw layout is confirmed.
