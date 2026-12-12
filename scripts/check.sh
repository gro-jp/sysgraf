#!/bin/sh
set -eu
# Native KCL subprocess tests have real deadlines; avoid CPU oversubscription.
export RUST_TEST_THREADS="${RUST_TEST_THREADS:-4}"
cd "$(dirname "$0")/.."
cargo fmt --check
cargo fmt --manifest-path vendor/rustc_span/Cargo.toml -- --check
cargo test -p rustc_span --lib --locked
rustfmt --edition 2024 --check vendor/kcl-sema/src/pre_process/config.rs vendor/kcl-sema/src/ty/into.rs vendor/kcl-sema/src/ty/unify.rs vendor/kcl-sema/src/ty/union_tests.rs
cargo test -p kcl-sema --lib --locked
cargo clippy --all-targets --no-deps --locked -- -D warnings
cargo build --bins --locked
cargo test --locked
npm test
python3 -m unittest discover -s tests -p 'test_*.py'
python3 scripts/check_docs.py
./scripts/e2e.sh
