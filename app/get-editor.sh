#!/bin/sh
# Gets Penpal's editor at one fixed version, into penpal-editor/. The editor has a repository of its own:
# https://github.com/mmichelli/penpal-editor. The version is the one line `rev=` below.
# A newer editor: write its version here, then ./build.sh, ./same-as-live.sh and ./test.sh.
#   PENPAL_EDITOR=/a/clone   uses a clone that is already here. Without it, a clone beside this repository
#                            (../../penpal-editor) is used when there is one, and else it is fetched.
set -e
cd "$(dirname "$0")"
rev=13d24f2ee36d36281fb02251f9ceca0cf1ba6a93
[ "$(cat penpal-editor/.rev 2>/dev/null)" != "$rev" ] || exit 0
from=${PENPAL_EDITOR:-}
[ -n "$from" ] || [ ! -d ../../penpal-editor/.git ] || from=../../penpal-editor
if [ -z "$from" ]; then
  from=penpal-editor.git
  [ -d "$from" ] || git clone -q --bare https://github.com/mmichelli/penpal-editor "$from"
  git -C "$from" cat-file -e "$rev^{commit}" 2>/dev/null || git -C "$from" fetch -q origin '+refs/heads/*:refs/heads/*'
fi
git -C "$from" cat-file -e "$rev^{commit}" 2>/dev/null || { echo "get-editor.sh: $from has no version $rev" >&2; exit 1; }
# What the checker has built, and what it fetched, is kept: it takes a quarter of an hour to make again.
rm -rf penpal-editor.kept && mkdir penpal-editor.kept
for kept in target erle.git; do [ ! -e "penpal-editor/engine/$kept" ] || mv "penpal-editor/engine/$kept" penpal-editor.kept/; done
rm -rf penpal-editor && mkdir penpal-editor
git -C "$from" archive "$rev" | tar x -C penpal-editor
for kept in target erle.git; do [ ! -e "penpal-editor.kept/$kept" ] || mv "penpal-editor.kept/$kept" penpal-editor/engine/; done
rmdir penpal-editor.kept
echo "$rev" > penpal-editor/.rev
echo "penpal-editor/ is the editor at $rev"
