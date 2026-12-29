#!/bin/sh
# Connected screens without a picture are lit by the greeter, on start and
# when one goes dark while it runs (a screen plugged in, or back from a deep
# sleep, that the X server left without a mode).
#
#   tests/screens.sh BIN RANDR XSHOT OUTDIR
#
# BIN is nirulogin, RANDR the helper from `cargo build --example randr`,
# XSHOT the screenshot helper. Xvfb ignores a CRTC being turned off, so this
# runs a private Xorg with the dummy driver (xserver-xorg-video-dummy), as
# the calling user, without input devices or a VT. It skips when that driver
# is not installed. A preview must never touch the screens.
set -eu

BIN=$(readlink -f "$1")
RANDR=$(readlink -f "$2")
XSHOT=$(readlink -f "$3")
OUT=$4
HERE=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
XORG=
for candidate in /usr/lib/xorg/Xorg /usr/libexec/Xorg; do
  [ -x "$candidate" ] && XORG=$candidate && break
done
if [ -z "$XORG" ] || ! ls /usr/lib/xorg/modules/drivers/dummy_drv.so /usr/lib*/xorg/modules/drivers/dummy_drv.so >/dev/null 2>&1; then
  echo "SKIP: Xorg with the dummy driver is not installed"
  exit 0
fi
mkdir -p "$OUT"
OUT=$(readlink -f "$OUT")
TMP=$(mktemp -d)
PIDS=
cleanup() {
  for p in $PIDS; do kill "$p" 2>/dev/null || :; done
  rm -rf "$TMP"
}
trap cleanup EXIT INT TERM
fail() { echo "FAIL: $*" >&2; cat "$TMP/greeter.log" >&2 2>/dev/null || :; exit 1; }

cat > "$TMP/dummy.conf" <<'CONF'
Section "ServerFlags"
  Option "AutoAddDevices" "false"
  Option "AutoEnableDevices" "false"
  Option "DontVTSwitch" "true"
EndSection
Section "Device"
  Identifier "dummy"
  Driver "dummy"
  VideoRam 256000
EndSection
Section "Monitor"
  Identifier "monitor"
  HorizSync 5.0-1000.0
  VertRefresh 5.0-200.0
EndSection
Section "Screen"
  Identifier "screen"
  Device "dummy"
  Monitor "monitor"
  DefaultDepth 24
  SubSection "Display"
    Depth 24
    Virtual 8192 4096
  EndSubSection
EndSection
CONF

state() { "$RANDR" state > "$TMP/state.txt"; cat "$TMP/state.txt"; }
lit() { state >/dev/null; grep -q ' connected lit$' "$TMP/state.txt"; }
wait_lit() {
  i=0
  until lit; do
    i=$((i + 1)); [ "$i" -lt 50 ] || return 1
    sleep 0.1
  done
}

export DISPLAY=:${NIRULOGIN_SCREENS_DISPLAY:-94}
# Xorg takes -config relative to the directory it runs in when not root.
(cd "$TMP" && exec "$XORG" "$DISPLAY" -config dummy.conf -logfile "$TMP/xorg.log" \
  -nolisten tcp -noreset -novtswitch -sharevts) >/dev/null 2>&1 &
PIDS="$PIDS $!"
i=0
until "$RANDR" state >/dev/null 2>&1; do
  i=$((i + 1)); [ "$i" -lt 100 ] || { cat "$TMP/xorg.log"; fail "Xorg did not start"; }
  sleep 0.1
done
lit || fail "the dummy screen is not lit at start"

# 1. A preview leaves a dark screen dark.
"$RANDR" off
lit && fail "randr off did not turn the screen off"
NIRULOGIN_THEME=/nonexistent "$BIN" --preview > "$TMP/preview.log" 2>&1 &
preview=$!; PIDS="$PIDS $preview"
sleep 2
kill -0 "$preview" 2>/dev/null || { cat "$TMP/preview.log" >&2; fail "the preview did not start"; }
lit && fail "a preview lit the screen"
kill "$preview" 2>/dev/null || :
echo "PASS: a preview never touches the screens"

# 2. The greeter lights a screen that is dark when it starts.
sock=$TMP/greetd.sock
python3 "$HERE/fake-greetd.py" "$sock" "$TMP/greetd.log" &
PIDS="$PIDS $!"
GREETD_SOCK=$sock NIRULOGIN_THEME=/nonexistent NIRULOGIN_USER=alice \
  NIRULOGIN_LAYOUTS=se NIRULOGIN_SESSION=/bin/true \
  "$BIN" > "$TMP/greeter.log" 2>&1 &
app=$!; PIDS="$PIDS $app"
wait_lit || fail "the greeter did not light the dark screen at start"
state > /dev/null
grep -q '^primary ' "$TMP/state.txt" || fail "no primary screen after lighting"
# The root grew back from the 64x64 an all-dark server shrinks to.
grep -q '^root 2048x1536$' "$TMP/state.txt" || { cat "$TMP/state.txt" >&2; fail "the root was not sized for the screen"; }
grep -q 'nirulogin: lit ' "$TMP/greeter.log" || fail "the greeter did not log what it lit"
sleep 2
"$XSHOT" "$OUT/screens-start.png"
echo "PASS: a screen dark at start is lit"

# 3. A screen that goes dark while the greeter runs is lit again.
"$RANDR" off
wait_lit || fail "the greeter did not light the screen again after it went dark"
sleep 2
kill -0 "$app" 2>/dev/null || fail "the greeter exited"
"$XSHOT" "$OUT/screens-again.png"
echo "PASS: a screen that went dark is lit again"
echo PASS
