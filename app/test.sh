#!/usr/bin/env bash
# All the tests: what the page does, the engine, a real Chrome, and speed. The speed is measured last, alone.
#   CHROME=<program>   BLOOD=<program>
set -uo pipefail
cd "$(dirname "$0")"
failed=0
run() { echo "== $1"; shift; "$@" || failed=1; }
run "the page" "${BLOOD:-blood}" test mix
[ "${1:-}" = quick ] || run "the engine" sh -c 'cd engine && cargo test --profile quick --offline --lib'
for one in writing waves help checks buttons threads seen typing; do run "Chrome: $one" node "tests/$one.mjs"; done
run "speed" node tests/speed.mjs
exit $failed
