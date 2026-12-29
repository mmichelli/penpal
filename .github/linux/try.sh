#!/usr/bin/env bash
# On a Linux with nothing on it: installs Penpal as somebody would, writes in it, takes what it suggests, opens and saves a file.
#   try.sh deb|folder          in a container, with Penpal.deb and Penpal-for-Linux.tar.gz here
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
apt-get -qq update
mkdir -p pictures
if [ "$1" = deb ]; then
    # First by itself, so that what it needs comes from what it says that it needs.
    apt-get -qq install -y --no-install-recommends ./Penpal.deb > /dev/null
    if ldd /usr/lib/penpal/bin/* | grep 'not found'; then exit 1; fi
fi
apt-get -qq install -y --no-install-recommends xvfb openbox xdotool imagemagick procps mesa-vulkan-drivers libvulkan1 libwayland-client0 libxkbcommon0 libxcb-randr0 libharfbuzz0b libfontconfig1 > /dev/null
useradd -m somebody 2>/dev/null || true
if [ "$1" = folder ]; then
    su somebody -c "tar xzf '$PWD/Penpal-for-Linux.tar.gz' -C ~ && ~/Penpal/install.sh"
fi
chmod a+rwx pictures
closed="$(su somebody -c 'find /usr/lib/penpal ~/Penpal ! -readable 2>/dev/null' || true)"
if [ -n "$closed" ]; then echo "Somebody may not read $closed"; exit 1; fi
cat > /tmp/write.sh <<'W'
set -euo pipefail
cd "$HOME"; export DISPLAY=:7 XDG_CURRENT_DESKTOP=ubuntu:GNOME WAYLAND_DISPLAY=wayland-none PENPAL_TEXTS="$HOME/texts"
PATH="$HOME/.local/bin:$PATH"; mkdir -p texts
Xvfb :7 -screen 0 1100x760x24 > /dev/null 2>&1 & sleep 1.5
openbox > /dev/null 2>&1 & sleep 1
shot() { import -window root "$PICTURES/$1.png"; }
key() { xdotool key --delay 60 "$1"; sleep "${2:-1}"; }
no() { echo "$1"; shot wrong; cat penpal.log; exit 1; }
kept() { cat texts/write.text.1 2>/dev/null || true; }
penpal > penpal.log 2>&1 & p=$!
sleep 6; kill -0 $p || no "Penpal closed by itself"
xdotool search --name '^Penpal$' > /dev/null || no "There is no window"
xdotool type --delay 40 "I could of won, but my freind was to fast."; sleep 7; shot written
echo "Kept: $(kept)"; kept | grep -q 'my freind was' || no "What was written is not kept"
pgrep -x penpal-checker > /dev/null || no "The checker does not run"
key F8; shot help
key ctrl+period 3; shot fixed
echo "After one fix: $(kept)"; kept | grep -q 'could have' || no "The first mistake is not fixed"
key Escape
printf 'Hello.\r\nI am writting to you.' > "A letter æøå.txt"
timeout 8 penpal "A letter æøå.txt" || no "There are two of them"
sleep 4; key ctrl+End; xdotool type --delay 40 " More."; sleep 2; key ctrl+s 2; shot letter
[ "$(cat "A letter æøå.txt")" = "$(printf 'Hello.\r\nI am writting to you. More.')" ] || no "The file is not saved as it should be"
xdotool search --name '^Penpal|letter' windowclose || true
sleep 3; if pgrep -x penpal-checker > /dev/null; then no "The checker is left behind"; fi
echo "It all works."
W
su somebody -c "PICTURES='$PWD/pictures' bash /tmp/write.sh"
