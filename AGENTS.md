# Repository Guidelines

## Project Structure & Module Organization
- `macos/hid-shim/`: Rust crate for the user-space HID shim (IOHIDManager + virtual gamepad).
- `hardware/`: CAD, schematics, PCB files, wiring diagrams.
- `scripts/`: Utilities (formatting, linting, release).
- `tests/`: Integration tests and fixtures.
- `docs/`: Design notes, protocol references, setup guides.
- `assets/`: Images, diagrams, and demo GIFs.

Keep modules small and focused (e.g., `src/translate.rs`, `src/hid.rs`). Prefer single responsibility per file.

## Build, Test, and Development Commands
- `make build` or `cargo build --manifest-path macos/hid-shim/Cargo.toml`: Build the shim.
- `make run` or `cargo run --manifest-path macos/hid-shim/Cargo.toml -- --log`: Run locally.
- `make test` or `cargo test --manifest-path macos/hid-shim/Cargo.toml`: Run tests.
- `make fmt` / `make lint` or `cargo fmt` / `cargo clippy`: Format and lint.

If a subproject lacks a `Makefile`, prefer native commands via `cargo` or the subproject’s toolchain.

## Coding Style & Naming Conventions
- Indentation: 4 spaces (Rust), 2 spaces (JSON/YAML).
- Filenames/dirs: `snake_case` (e.g., `translate_report.rs`).
- Types/structs/enums: `PascalCase`; functions/vars/modules: `snake_case`.
- Tools: `rustfmt` for formatting; `clippy` for linting.
- Keep functions focused and testable; avoid long functions (>100 LOC).

## Testing Guidelines
- Use `cargo test` for unit/integration tests.
- Naming: unit tests inline via `#[cfg(test)]`; integration tests under `macos/hid-shim/tests/`.
- Coverage target: ≥ 80% for core translation and HID mapping.
- Hardware-in-the-loop tests live in `tests/hil/` and may be skipped in CI.

## Commit & Pull Request Guidelines
- Use Conventional Commits: `feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`.
- Keep PRs small and focused; one logical change per PR.
- PRs include: description, linked issues, test plan, and screenshots/logs (e.g., HID dump screenshots).
- Update `docs/` and examples when behavior changes.

## Security & Configuration Tips
- Do not commit secrets or device IDs; use `.env` with `.env.example`.
- On macOS, no special entitlements required for this CLI; for auto-start, use a per-user `launchd` agent.
- Validate USB/HID descriptors to avoid OS prompts in target apps.

## Agent Notes (Automation-Friendly)
- Prefer `make` targets or `cargo` over ad-hoc commands.
- Keep patches minimal and atomic, scoped to related files.
- Document assumptions and test steps in PRs when behavior is inferred.
