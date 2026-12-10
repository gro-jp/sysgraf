#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
command -v cargo >/dev/null || { echo 'Install Rust from https://rustup.rs/ first.'; exit 1; }
cargo build --bins --locked
printf '\nReady. Run cargo run, then open http://127.0.0.1:3000\n'
