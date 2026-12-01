default:
    @just --list

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

check:
    cargo check --workspace --all-targets --locked

clippy:
    cargo clippy --workspace --all-targets --locked -- -D warnings

test:
    cargo test --workspace --locked

build:
    cargo build --workspace --locked

release:
    cargo build --workspace --release --locked

doc:
    cargo doc --workspace --no-deps --locked

ci: fmt-check check clippy test

clean:
    cargo clean
