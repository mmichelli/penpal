#!/usr/bin/env bash
# Packs penpal-editor/out/penpal, as ../window.sh made it, for others: out/Penpal.deb, for Ubuntu, Debian and Mint, and out/Penpal-for-Linux.tar.gz for every other Linux.
# To be built on the oldest Linux it is for (.github/workflows/linux.yml).   VERSION=0.4 linux/pack.sh
set -euo pipefail
cd "$(dirname "$0")/.."
folder=out/pack/Penpal deb=out/pack/deb
rm -rf out/pack
mkdir -p "$folder" "$deb/DEBIAN"
cp -r penpal-editor/out/penpal/bin penpal-editor/out/penpal/share "$folder/"
strip "$folder"/bin/*
# Everybody on the computer may read them.
chmod -R u=rwX,go=rX "$folder"
install -m755 linux/penpal linux/install.sh "$folder/"
install -m644 linux/penpal.desktop "$folder/"
install -m644 site/icons/icon-512.png "$folder/icon.png"
tar czf out/Penpal-for-Linux.tar.gz --owner=0 --group=0 -C out/pack Penpal

install -d "$deb/usr/lib/penpal" "$deb/usr/bin"
cp -r "$folder"/{penpal,bin,share} "$deb/usr/lib/penpal/"
ln -s ../lib/penpal/penpal "$deb/usr/bin/penpal"
install -Dm644 linux/penpal.desktop -t "$deb/usr/share/applications"
install -Dm644 site/icons/icon-512.png "$deb/usr/share/icons/hicolor/512x512/apps/penpal.png"
install -Dm644 ../write/LICENSES.txt "$deb/usr/share/doc/penpal/copyright"
# The last two draw the window, also where the computer has no graphics card that can.
cat > "$deb/DEBIAN/control" <<CONTROL
Package: penpal
Version: ${VERSION:-0.4}
Architecture: amd64
Maintainer: Mario Michelli <mmichelli@users.noreply.github.com>
Homepage: https://penpal.michelli.no
Section: editors
Priority: optional
Installed-Size: $(du -sk "$deb/usr" | cut -f1)
Depends: libc6 (>= 2.35), libgcc-s1, libwayland-client0, libxkbcommon0, libxcb1, libxcb-randr0, libharfbuzz0b, libfontconfig1, libfreetype6, libvulkan1, mesa-vulkan-drivers
Description: Write, and see which words may be mixed up
 An editor for people with dyslexia, and for everybody who mixes up words. It works without internet.
CONTROL
dpkg-deb --root-owner-group -Zxz --build "$deb" out/Penpal.deb
ls -l out/Penpal.deb out/Penpal-for-Linux.tar.gz
