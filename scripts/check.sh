#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo build --bins --locked
cargo test --locked
npm test
python3 -m unittest discover -s tests -p 'test_*.py'
python3 scripts/check_docs.py
./scripts/e2e.sh
