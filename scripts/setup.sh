#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
command -v cargo >/dev/null || { echo 'Install Rust from https://rustup.rs/ first.'; exit 1; }
command -v go >/dev/null || { echo 'Install Go 1.26+ from https://go.dev/doc/install first.'; exit 1; }
mkdir -p .tools
GOBIN="$(pwd)/.tools" go install cuelang.org/go/cmd/cue@v0.18.0
printf '\nReady. Run cargo run, then open http://127.0.0.1:3000\n'
