set shell := ["sh", "-cu"]

test:
    cargo test --workspace

check:
    cargo check --workspace

tiny:
    cargo check -p termium-core --no-default-features

tfetch:
    cargo run -p termium-cli -- tfetch

memstat:
    cargo run -p termium-cli -- memstat

fmt:
    cargo fmt --all -- --check

clippy:
    cargo clippy --workspace --all-targets -- -D warnings
