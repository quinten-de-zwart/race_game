

# Run the game (debug)
default:
    cargo run

# Show all available recipes
list:
    @just --list



# Run the game (release)
run-release:
    cargo run --release

# Build (debug)
build:
    cargo build

# Build (release)
build-release:
    cargo build --release

# Check the project compiles
check:
    cargo check

# Run all tests
test:
    cargo test

# Format the code
fmt:
    cargo fmt

# Check formatting (without changing files)
fmt-check:
    cargo fmt --check

# Lint with clippy
clippy:
    cargo clippy --all-targets -- -D warnings

# Everything: check + fmt + clippy
lint: fmt-check check clippy

# Clean build artifacts
clean:
    cargo clean
