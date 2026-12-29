#!/usr/bin/env bash
# In a virtual machine: a real GNOME desktop, as Ubuntu has it. Penpal is installed, started from the programs, written in and closed.
# Is there a bar at the top of the window, to move and close it with?     Needs Penpal.deb here.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
sudo apt-get -qq update
sudo -E apt-get -qq install -y --no-install-recommends gnome-shell gnome-session-bin ubuntu-session yaru-theme-gtk yaru-theme-gnome-shell xwayland dbus-user-session xdotool > /dev/null
sudo -E apt-get -qq install -y --no-install-recommends ./Penpal.deb > /dev/null
mkdir -p pictures
export PICTURES="$PWD/pictures" XDG_CURRENT_DESKTOP=ubuntu:GNOME XDG_SESSION_TYPE=wayland LIBGL_ALWAYS_SOFTWARE=1 XDG_RUNTIME_DIR=/tmp/run-gnome
mkdir -p -m700 "$XDG_RUNTIME_DIR"
cat > /tmp/in.sh <<'W'
set -euo pipefail
gnome-shell --headless --wayland --unsafe-mode --virtual-monitor 1280x800 > /tmp/gnome.log 2>&1 & g=$!
call() { gdbus call --session --dest org.gnome.Shell --object-path "$1" --method "$2" "${@:3}"; }
ask() { call /org/gnome/Shell org.gnome.Shell.Eval "$1"; }
shot() { call /org/gnome/Shell/Screenshot org.gnome.Shell.Screenshot.Screenshot false false "$PICTURES/$1.png" > /dev/null; }
no() { echo "$1"; shot wrong || true; tail -30 /tmp/gnome.log; exit 1; }
for i in $(seq 40); do ask '1' > /dev/null 2>&1 && break; sleep 1; done
sleep 4; ask 'Main.overview.hide()' > /dev/null || no "There is no GNOME"
echo "GNOME: $(gnome-shell --version)"
[ "$(ask "Shell.AppSystem.get_default().lookup_app('penpal.desktop').get_name()")" = "(true, '\"Penpal\"')" ] || no "Penpal is not among the programs"
ask "Shell.AppSystem.get_default().lookup_app('penpal.desktop').activate()" > /dev/null
sleep 9
p="$(pgrep -f '/usr/lib/penpal/bin/penpal$' | head -1)" || no "Penpal is not running"
eval "$(tr '\0' '\n' < "/proc/$p/environ" | grep -E '^(DISPLAY|XAUTHORITY)=' | sed 's/^/export /')"
windows="$(ask "global.get_window_actors().map(a => a.meta_window).map(w => [w.title, w.decorated, w.get_client_type(), Shell.WindowTracker.get_default().get_window_app(w)?.get_id()].join(' ')).join(', ')")"
echo "Windows: $windows"
shot opened
case "$windows" in *"Penpal true"*penpal.desktop*) ;; *) no "The window has no bar at the top, or is not known as Penpal" ;; esac
xdotool type --delay 50 "I could of won, but my freind was to fast."; sleep 7
text="$HOME/.local/share/penpal/write.text.1"
echo "Kept: $(cat "$text")"; grep -q 'my freind was' "$text" || no "What was written is not kept"
xdotool key F8; sleep 1; shot help
xdotool key ctrl+period; sleep 3; shot fixed
grep -q 'could have' "$text" || no "The first mistake is not fixed"
ask "global.get_window_actors().map(a => a.meta_window).filter(w => w.title == 'Penpal').forEach(w => w.delete(global.get_current_time()))" > /dev/null
sleep 3; if pgrep -x penpal-checker > /dev/null; then no "It does not close"; fi
echo "It all works in GNOME."; kill $g
W
dbus-run-session -- bash /tmp/in.sh
