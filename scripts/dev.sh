#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

gateway_pid=""
web_pid=""

cleanup() {
  trap - EXIT INT TERM
  if [[ -n "$web_pid" ]]; then
    kill "$web_pid" 2>/dev/null || true
  fi
  if [[ -n "$gateway_pid" ]]; then
    kill "$gateway_pid" 2>/dev/null || true
  fi
  wait 2>/dev/null || true
}

trap cleanup EXIT INT TERM

cargo build -p goldenbee-gateway
./target/debug/goldenbee-gateway &
gateway_pid=$!

bun run --filter @goldenbee/gateway-sdk build
(
  cd apps/web
  exec bunx vite
) &
web_pid=$!

wait -n
status=$?
cleanup
exit "$status"
