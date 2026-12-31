#!/bin/sh
# Gets the library that the checker needs changed, at the version it uses, and changes it (harper.patch): it kept its
# dictionary twice, and 64 MB more after the first word that is like no other, and printed in the middle of our answers. It also
# carried a book of synonyms that no rule of ours asks, and a neural net that finds phrases, where its own small finder gives
# the same answers: half of what had to be fetched.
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
