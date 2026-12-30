#!/usr/bin/env bash
# Makes out/: index.html (the word finder), and write/ (the editor, with what its full checker needs).
#   MODEL=<folder>   the model for typing (default ~/.cache/erle/typing-1)
#   ERLE=<folder>    Erle's own repository, the first time (see engine/get-erle.sh)
set -euo pipefail
cd "$(dirname "$0")"
blood="${BLOOD:-blood}"
model="${MODEL:-$HOME/.cache/erle/typing-1}"
mkdir -p out/write
[ -d engine/erle ] || engine/get-erle.sh
[ -d engine/parts ] || engine/get-parts.sh
# The folders of whoever builds this are kept out of what is published.
(cd engine && nice cargo build --release --offline -j4 --lib --target wasm32-unknown-unknown \
    --config "target.wasm32-unknown-unknown.rustflags=['--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo', '--remap-path-prefix=$PWD=engine']")

# Each file has its first letters of a checksum in its name, so that a browser never mixes old and new.
rm -f out/write/checker-*.gz
names=()
pack() {
    local name="checker-$2-$(sha256sum "$1" | cut -c1-10).gz"
    gzip -9 -n -c "$1" > "out/write/$name"
    names+=("\"$name\"")
}
pack engine/target/wasm32-unknown-unknown/release/engine.wasm engine
pack "$model/layers.onnx" layers
pack "$model/table.bin" table
pack "$model/words.json" words
(IFS=,; echo "[${names[*]}]") > out/files.json

# Fetched the first time somebody asks for another word.
gzip -9 -n -c others/others.txt > out/write/others.gz

"$blood" pkg lock
for name in finder editor; do
    "$blood" build "$name.root" -o "out/$name.wasm" --emit cdylib --target wasm32-unknown-unknown --opt z
done
"$blood" build site.main -o out/build
./out/build
{ (cd engine && python3 licences.py); printf '\n%s\n\n' "$(printf '=%.0s' {1..80})"; cat others/CREDITS.md; printf '\n%s\n\n' "$(printf '=%.0s' {1..80})"; cat others/RUNTIME.txt; } > out/write/LICENSES.txt
