#!/usr/bin/env bash
# Is the site that is built here the site that is published? Byte for byte.
# It builds in out/ and in a folder of its own, and compares with the files as they are committed in this
# repository: write/ (the editor), index.html (the word finder), no/index.html (the Norwegian one) and credits.html. Nothing published is touched.
#   ./same-as-live.sh          builds, then compares
#   ./same-as-live.sh built    compares what ./build.sh made last
#   ./same-as-live.sh break    the twin: a changed letter in the editor's page, and one in the word finders, have to be noticed
set -uo pipefail
cd "$(dirname "$0")"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT

# The site as it is committed.
mkdir "$work/live" "$work/built"
git -C .. archive HEAD write index.html no/index.html credits.html | tar x -C "$work/live"

# The site as it is built: write/ by build.sh, and the three pages that ../build.py makes, from a copy of what it reads.
built() {
    local to="$1" template="${2:-../template.html}"
    mkdir -p "$to/site"
    cp -r out/write "$to/site/write"
    cp ../build.py ../credits.template.html ../host.html ../CREDITS.md ../words.json "$to/site/"
    cp "$template" "$to/site/template.html"
    cp -r ../drawings ../fonts ../no "$to/site/"
    python3 "$to/site/build.py" > /dev/null || return 1
    mkdir -p "$to/write" "$to/no"
    cp "$to/site/write/"* "$to/write/"; cp "$to/site/index.html" "$to/site/credits.html" "$to/"; cp "$to/site/no/index.html" "$to/no/"
    rm -rf "$to/site"
}

# Every file of the one and of the other, by name.
compare() {
    local built="$1" live="$2" bad=0 same=0 file
    while read -r file; do
        if [ ! -f "$built/$file" ]; then echo "  WRONG  $file is published, and is not built"; bad=$((bad + 1))
        elif [ ! -f "$live/$file" ]; then echo "  WRONG  $file is built, and is not published"; bad=$((bad + 1))
        elif cmp -s "$built/$file" "$live/$file"; then echo "  same   $file  ($(stat -c %s "$live/$file") bytes)"; same=$((same + 1))
        else echo "  WRONG  $file differs: $(cmp "$built/$file" "$live/$file" 2>&1 | sed 's/.* differ: //')"; bad=$((bad + 1)); fi
    done < <( (cd "$built" && find . -type f; cd "$live" && find . -type f) | sed 's|^\./||' | sort -u)
    echo "the site: $same files the same to the byte, $bad wrong"
    [ $bad = 0 ]
}

if [ "${1:-}" = break ]; then
    [ -f out/write/index.html ] || { echo "same-as-live: run ./build.sh first"; exit 1; }
    built "$work/built" || { echo "same-as-live: ../build.py did not work"; exit 1; }
    sed -i '0,/Undo/s//Undu/' "$work/built/write/index.html"
    said="$(compare "$work/built" "$work/live")"
    grep -q "WRONG  write/index.html differs" <<< "$said" && grep -q ", 1 wrong$" <<< "$said" || { echo "the twin FAILED: a changed letter in the editor's page went unnoticed"; exit 1; }
    echo "the twin: one changed letter in the editor's page is noticed, and nothing else is called wrong"
    sed '0,/Words that are easy/s//Wurds that are easy/' ../template.html > "$work/template.html"
    built "$work/other" "$work/template.html" || { echo "same-as-live: ../build.py did not work"; exit 1; }
    said="$(compare "$work/other" "$work/live")"
    # The Norwegian page is made from the same template, and shows it too.
    grep -q "WRONG  index.html differs" <<< "$said" && grep -q "WRONG  no/index.html differs" <<< "$said" && grep -q ", 2 wrong$" <<< "$said" || { echo "the twin FAILED: a changed letter in the word finder went unnoticed"; exit 1; }
    echo "the twin: one changed letter in the word finder is noticed, in both languages, and nothing else is called wrong"
    exit 0
fi

echo "the site as committed at $(git -C .. rev-parse --short HEAD), and the editor at $(cut -c1-7 penpal-editor/.rev 2>/dev/null || echo "no version yet")"
[ "${1:-}" = built ] || ./build.sh > "$work/build.log" 2>&1 || { tail -20 "$work/build.log"; echo "same-as-live: it does not build"; exit 1; }
built "$work/built" || { echo "same-as-live: ../build.py did not work"; exit 1; }
bad=0
compare "$work/built" "$work/live" || bad=1
# The editor's own folder makes the same page by itself: the pieces Penpal adds are the manifest and the icons only.
for file in index.html worker.js offline.js; do
    cmp -s penpal-editor/out/write/$file out/write/$file || { echo "  WRONG  write/$file is not the one the editor makes in its own folder"; bad=1; }
done
others="$(git -C .. ls-files | grep -v '^app/\|^write/\|^\.github/\|^docs/\|^index.html$\|^no/index.html$\|^credits.html$' | grep -c '\.html$\|\.png$\|\.ico$\|\.svg$\|\.woff2$\|\.ttf$\|^CNAME$')"
echo "$others other published files (pages, pictures, letters) are not built: they are as they are committed"
[ $bad = 0 ] && echo "same-as-live: byte for byte" || echo "same-as-live: FAILED"
exit $bad
