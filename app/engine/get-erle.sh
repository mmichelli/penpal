#!/bin/sh
# Gets Erle's checker at one fixed version, and adds what is not in Erle yet (browser.patch): its newer model for
# typing, read from memory and without threads, as a browser needs it.
# ERLE=/a/clone uses a clone that is already here.
set -e
cd "$(dirname "$0")"
rev=10a0920
from=${ERLE:-}
if [ -z "$from" ]; then
  from=erle.git
  [ -d "$from" ] || git clone -q --bare --filter=blob:none https://github.com/mmichelli/erle "$from"
fi
rm -rf erle && mkdir erle
git -C "$from" archive "$rev" Cargo.toml Cargo.lock LICENSE crates/core crates/tidy | tar x -C erle
sed -i 's/^members = .*/members = ["crates\/core", "crates\/tidy"]/' erle/Cargo.toml
[ "$1" = plain ] || patch -s -p1 -d erle < browser.patch
