CRATE := macos/hid-shim

.PHONY: all build run clean fmt lint test

all: build

build:
	cargo build --manifest-path $(CRATE)/Cargo.toml

run:
	cargo run --manifest-path $(CRATE)/Cargo.toml -- --log

fmt:
	cargo fmt --manifest-path $(CRATE)/Cargo.toml

lint:
	cargo clippy --manifest-path $(CRATE)/Cargo.toml -- -D warnings

test:
	cargo test --manifest-path $(CRATE)/Cargo.toml

clean:
	cargo clean --manifest-path $(CRATE)/Cargo.toml
