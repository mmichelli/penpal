#!/bin/sh
# Gets the two libraries that the checker needs changed, at the versions it uses, and changes them (harper.patch, tract.patch).
#   harper-core   kept its dictionary twice, and 64 MB more after the first word that is like no other
#   tract-linalg  had no quick way to unpack small weights in a browser
set -e
cd "$(dirname "$0")"
rm -rf parts && mkdir parts
get() {
  kept=$(ls "${CARGO_HOME:-$HOME/.cargo}"/registry/cache/*/"$1-$2.crate" 2>/dev/null | head -1)
  if [ -n "$kept" ]; then cp "$kept" parts/part.crate; else curl -sSfL -o parts/part.crate "https://static.crates.io/crates/$1/$1-$2.crate"; fi
  echo "$3  parts/part.crate" | sha256sum -c --quiet
  tar xzf parts/part.crate -C parts && rm parts/part.crate && mv "parts/$1-$2" "parts/$1"
  [ "$5" = plain ] || patch -s -p1 -d "parts/$1" < "$4"
}
get harper-core 3.2.0 e297ce4ebe1d64b3dc938cf02e7b6b692634c069dc4c67549941bd5cf7b85754 harper.patch "$1"
get tract-linalg 0.23.12 4a005c6646c170ecee8dd1669f8e4ebddffd0d4f13dc9f0a7109a8a89b331bc8 tract.patch "$1"
