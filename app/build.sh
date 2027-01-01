#!/usr/bin/env bash
# Makes out/: index.html (the word finder), and write/ (the editor, with what its full checker needs).
# The editor is not kept in this repository: get-editor.sh puts it in penpal-editor/, at the version written there.
#   MODEL=<folder>           the model for typing (default ~/.cache/erle/typing-1)
#   ERLE=<folder>            Erle's own repository, the first time (see penpal-editor/engine/get-erle.sh).
#                            A clone beside this repository (../../erle) is used when there is one.
#   PENPAL_EDITOR=<folder>   a clone of the editor (see get-editor.sh)
set -euo pipefail
cd "$(dirname "$0")"
blood="${BLOOD:-blood}"
./get-editor.sh
[ -n "${ERLE:-}" ] || [ ! -d ../../erle/.git ] || export ERLE="$(realpath ../../erle)"

# The editor's own build, with the words and drawings of this site: the full checker in four files with a checksum in
# each name, other words, and whose work is in it.
WORDS="$(realpath ..)" penpal-editor/build.sh
mkdir -p out/write
rm -f out/write/checker-*.gz
cp penpal-editor/out/write/checker-*.gz penpal-editor/out/write/others.gz penpal-editor/out/write/LICENSES.txt out/write/
cp penpal-editor/out/files.json out/

# Penpal's own pages: the word finder, and the editor's page with Penpal's manifest and icons beside it.
"$blood" pkg lock
for name in finder editor; do
    "$blood" build "$name.root" -o "out/$name.wasm" --emit cdylib --target wasm32-unknown-unknown --opt z
done
"$blood" build site.main -o out/build
./out/build
