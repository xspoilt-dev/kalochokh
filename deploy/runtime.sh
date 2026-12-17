#!/bin/bash
set -euo pipefail
case "$1" in
  web)
    node bootstrap/ssr/app.js &
    renderer=$!
    kalochokh serve --host 0.0.0.0 --port 8000 &
    server=$!
    trap 'kill "$server" "$renderer" 2>/dev/null || true' EXIT
    trap 'exit 0' TERM INT
    wait -n
    exit 1
    ;;
  scheduler)
    while true; do
      kalochokh schedule:run --no-interaction
      sleep $((60 - $(date +%s) % 60))
    done
    ;;
  *) exit 2 ;;
esac
