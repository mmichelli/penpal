#!/bin/sh
# Makes Penpal in a window of its own, in penpal-editor/out/ (penpal for Linux; on Windows, penpal-windows).
# The window is the editor's, at the version in get-editor.sh. Penpal's own go into it from here: the words and
# drawings, the icons, and whose work it is, as the web page says it (../write/LICENSES.txt).
#   KIT, WGPU, MODEL, BLOOD   see the top of penpal-editor/make/make.blood
set -e
cd "$(dirname "$0")"
./get-editor.sh
cd penpal-editor
[ -d engine/erle ] || engine/get-erle.sh
[ -d engine/parts ] || engine/get-parts.sh
mkdir -p out/write
cp ../../write/LICENSES.txt out/write/
"${BLOOD:-blood}" pkg fetch
WORDS=../.. ICONS=../site/icons "${BLOOD:-blood}" run make.main
