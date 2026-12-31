#!/usr/bin/env bash
# All the tests: what the page does, the engine, a real Chrome, and speed. The speed is measured last, alone.
#   CHROME=<program>   BLOOD=<program>
set -uo pipefail
cd "$(dirname "$0")"
failed=0
run() { echo "== $1"; shift; "$@" || failed=1; }
run "the page" "${BLOOD:-blood}" test mix
[ "${1:-}" = quick ] || run "the engine" sh -c 'cd engine && cargo test --profile quick --offline --lib'
# Three at a time: each has a Chrome and ports of its own.
export log="$(mktemp -d)"
printf "%s\n" "1 writing" "2 waves" "3 help" "4 checks" "5 buttons" "6 threads" "7 seen" "8 past" "9 offline" "10 review" "11 pinch" "12 others" "13 doer" "14 which" "15 doubt" "16 reasons" "17 learnt" "18 swearing" "19 keys" | xargs -P3 -L1 sh -c 'SIDE=$0 node "tests/$1.mjs" > "$log/$1" 2>&1 || touch "$log/failed"; echo "== Chrome: $1"; cat "$log/$1"'
[ ! -e "$log/failed" ] || failed=1
run "Chrome: typing" node tests/typing.mjs
run "speed" node tests/speed.mjs
exit $failed
