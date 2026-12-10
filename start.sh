#!/bin/sh
set -eu
cd "$(dirname "$0")"
export SYSGRAF_ROOT="$(pwd)"
export SYSGRAF_MODEL_WORKER="$SYSGRAF_ROOT/sgf-model"
port="${PORT:-3000}"
url="http://127.0.0.1:$port"
( sleep 2; if command -v open >/dev/null 2>&1; then open "$url"; elif command -v xdg-open >/dev/null 2>&1; then xdg-open "$url"; fi ) &
printf 'Starting SysGraf at %s. Press Ctrl+C to stop.\n' "$url"
exec ./sysgraf
