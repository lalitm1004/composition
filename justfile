# Task runner for composition.

default:
    just test

build:
    cargo build --workspace

release:
    cargo build --release --workspace

test:
    cargo nextest run

lint:
    cargo clippy --workspace --all-targets

fmt:
    cargo fmt --all

run path=".":
    cargo run -- {{path}}
