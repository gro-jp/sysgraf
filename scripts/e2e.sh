#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
project_root="$(pwd)"
test_root="$(mktemp -d)"
server_pid=''
cleanup() { if [ -n "$server_pid" ]; then kill "$server_pid" 2>/dev/null || true; wait "$server_pid" 2>/dev/null || true; fi; rm -rf "$test_root"; }
trap cleanup EXIT INT TERM
cp -R models static "$test_root/"
export SYSGRAF_TEST_CODEX=1
export SYSGRAF_CODEX="$project_root/tests/fixtures/codex.py"
export SYSGRAF_AGY="$project_root/tests/fixtures/assistant.py"
export SYSGRAF_CLAUDE="$project_root/tests/fixtures/assistant.py"
cp "$project_root/tests/fixtures/generation/runtime.py" "$test_root/generator-runtime.py"
chmod 700 "$test_root/generator-runtime.py"
export SYSGRAF_GENERATOR_RUNTIME="$test_root/generator-runtime.py"
export SYSGRAF_GENERATOR_IMAGE="test-image"
export SYSGRAF_GENERATOR_TRACE="$test_root/generator-runtime-trace"
export SYSGRAF_MODEL_WORKER="$project_root/target/debug/sgf-model"
export SYSGRAF_ROOT="$test_root"
export PORT="${SYSGRAF_TEST_PORT:-3197}"
export BASE_URL="http://127.0.0.1:$PORT"
cargo build --bins --locked
"$project_root/target/debug/sysgraf" > "$test_root/server.log" 2>&1 &
server_pid=$!
ready=0
for i in $(seq 1 60); do
  if ! kill -0 "$server_pid" 2>/dev/null; then cat "$test_root/server.log"; exit 1; fi
  if grep -Fq "SysGraf is ready at $BASE_URL" "$test_root/server.log" && curl -fsS "$BASE_URL/api/workspace" >/dev/null; then ready=1; break; fi
  sleep 1
done
if [ "$ready" -ne 1 ]; then cat "$test_root/server.log"; exit 1; fi
npm run test:e2e -- "$@"
