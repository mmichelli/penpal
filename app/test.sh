#!/usr/bin/env bash
# All the tests: what the page does, the engine, a real Chrome, and speed. The speed is measured last, alone.
# The editor's tests are the editor's own, in penpal-editor/ at the version in get-editor.sh. They are run from
# here, and Chrome and speed try the page this site publishes: ../write.
#   CHROME=<program>   BLOOD=<program>
set -uo pipefail
cd "$(dirname "$0")"
failed=0
run() { echo "== $1"; shift; "$@" || failed=1; }
./get-editor.sh || exit 1
export WRITE="$(realpath ../write)"
run "the page" "${BLOOD:-blood}" test mix
run "the word finder" "${BLOOD:-blood}" test finding
run "the Norwegian page" ./norsk.py
run "the Norwegian page, broken" ./norsk.py break
[ "${1:-}" = quick ] || run "the engine" sh -c 'cd penpal-editor/engine && cargo test --profile quick --offline --lib'
run "Chrome: the Norwegian page" node norsk.mjs
# Three at a time: each has a Chrome and ports of its own.
export log="$(mktemp -d)"
printf "%s\n" "1 writing" "2 waves" "3 help" "4 checks" "5 buttons" "6 threads" "7 seen" "8 past" "9 offline" "10 review" "11 pinch" "12 others" "13 doer" "14 which" "15 doubt" "16 reasons" "17 learnt" "18 swearing" "19 keys" "20 norsk" "21 markdown" "22 near" "23 ahead" | xargs -P3 -L1 sh -c 'SIDE=$0 node "penpal-editor/tests/$1.mjs" > "$log/$1" 2>&1 || touch "$log/failed"; echo "== Chrome: $1"; cat "$log/$1"'
[ ! -e "$log/failed" ] || failed=1
run "Chrome: typing" node penpal-editor/tests/typing.mjs
run "speed" node penpal-editor/tests/speed.mjs
# Typing once more, in a long text full of Markdown. Last, and alone like the two before it.
run "Chrome: typing in a text with Markdown" env MARKDOWN=1 node penpal-editor/tests/typing.mjs
exit $failed
