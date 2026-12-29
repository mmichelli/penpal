#!/bin/sh
# Puts Penpal among your programs, for you alone. Run it again with a newer version to update.
#   ./install.sh          ./install.sh remove          (your texts stay)
set -eu
data="${XDG_DATA_HOME:-$HOME/.local/share}"
home="$HOME/.local/lib/penpal"
from="$(dirname "$(readlink -f "$0")")"
[ "$from" != "$home" ] || { echo "Run the install.sh of the folder you unpacked."; exit 1; }
rm -rf "$home"
rm -f "$HOME/.local/bin/penpal" "$data/applications/penpal.desktop" "$data/icons/hicolor/512x512/apps/penpal.png"
if [ "${1:-}" = remove ]; then echo "Penpal is gone. Your texts are still in $HOME/.local/share/penpal."; exit; fi
mkdir -p "$home" "$HOME/.local/bin" "$data/applications" "$data/icons/hicolor/512x512/apps"
cp -r "$from/penpal" "$from/bin" "$from/share" "$home/"
ln -s "$home/penpal" "$HOME/.local/bin/penpal"
sed "s|^Exec=penpal|Exec=\"$home/penpal\"|" "$from/penpal.desktop" > "$data/applications/penpal.desktop"
cp "$from/icon.png" "$data/icons/hicolor/512x512/apps/penpal.png"
echo "Penpal is among your programs now."
