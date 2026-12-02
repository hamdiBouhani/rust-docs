.PHONY: all run fmt fmt-check check lint test build clean

# Show the common project commands.
all: fmt-check check lint test

# Run the binary.
run:
	cargo run

# Format all Rust source code with rustfmt.
fmt:
	cargo fmt

# Check formatting without changing any files.
fmt-check:
	cargo fmt --check

# Type-check the project faster than a full build.
check:
	cargo check

# Run rustfmt and clippy against the project.
lint:
	cargo fmt --check
	cargo clippy --all-targets --all-features -- -D warnings

# Run all unit and documentation tests.
test:
	cargo test

# Compile an optimized executable.
build:
	cargo build

# Remove Cargo build output.
clean:
	cargo clean
