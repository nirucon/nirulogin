#!/bin/sh
# Keyboard-only end-to-end test of every look under Xvfb, with a fake greetd.
#
#   tests/xvfb.sh BIN XSHOT OUTDIR [STYLES]
#
# BIN is the nirulogin binary, XSHOT the screenshot helper
# (`cargo build --example xshot`), OUTDIR gets screenshots, logs and cpu.txt.
# For each style it:
#   1. starts the greeter against a fake greetd on a 1920x1080 screen (Xvfb
#      has no second active RandR monitor; the two monitor composition is
#      covered by the snapshot unit test);
#   2. signs in with a wrong password (error shown, still running);
#   3. switches the keyboard layout with F2;
#   4. tabs to Power off and Restart, opens each confirmation and cancels it
#      with Escape (no power action is ever started);
#   5. turns Caps Lock on and off;
#   6. tabs round to the password, signs in with the right one and checks the
#      greeter exits after greetd's Success, with the expected start_session;
#   7. measures the greeter's CPU over 30 s of idling (NIRULOGIN_CPU_SECONDS);
#   8. runs `--preview` with GREETD_SOCK set and checks it never connects;
#   9. checks the keyboard lighting helper (a stand-in for NIRUX's
#      `nirux-core keyboard greeter`) runs with the theme's minutes while the
#      greeter runs, is stopped when it exits, and never runs in a preview.
# Never run this against a real greetd or on a real greeter.
set -eu

BIN=$(readlink -f "$1")
XSHOT=$(readlink -f "$2")
OUT=$3
STYLES=${4:-ascii classic chrome deck studio haxxrain-calm}
CPU_SECONDS=${NIRULOGIN_CPU_SECONDS:-30}
HERE=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
mkdir -p "$OUT"
OUT=$(readlink -f "$OUT")
TMP=$(mktemp -d)
PIDS=
cleanup() {
  for p in $PIDS; do kill "$p" 2>/dev/null || :; done
  rm -rf "$TMP"
}
trap cleanup EXIT INT TERM

fail() { echo "FAIL: $*" >&2; exit 1; }
key() { xdotool key --clearmodifiers "$@"; sleep 0.4; }
shot() { "$XSHOT" "$OUT/$1.png"; }
alive() { kill -0 "$1" 2>/dev/null; }

cpu_ticks() { awk '{print $14 + $15}' "/proc/$1/stat"; }

# The keyboard lighting helper: it records its arguments and its SIGTERM.
cat > "$TMP/kb-helper" <<'SH'
#!/bin/sh
echo "start $*" >> "$KB_LOG"
trap 'echo term >> "$KB_LOG"; exit 0' TERM
while :; do sleep 0.1; done
SH
chmod 755 "$TMP/kb-helper"
export NIRULOGIN_KEYBOARD_HELPER="$TMP/kb-helper"

# NIRULOGIN_DISPLAY_BASE: the styles use the displays after it (:98 on).
display=${NIRULOGIN_DISPLAY_BASE:-97}
: > "$OUT/cpu.txt"
for style in $STYLES; do
  display=$((display + 1))
  export DISPLAY=:$display
  Xvfb "$DISPLAY" -screen 0 1920x1080x24 -nolisten tcp >/dev/null 2>&1 &
  xvfb=$!; PIDS="$PIDS $xvfb"
  sleep 1.5
  sock=$TMP/greetd-$style.sock
  log=$OUT/greetd-$style.log
  : > "$log"
  python3 "$HERE/fake-greetd.py" "$sock" "$log" &
  fake=$!; PIDS="$PIDS $fake"
  printf 'background = "0f0f10"\nfocus = "5a5a60"\nstyle = "%s"\nkeyboard_idle_off_minutes = 9\n' "$style" > "$TMP/theme.toml"
  export KB_LOG="$OUT/keyboard-$style.log"
  : > "$KB_LOG"
  GREETD_SOCK=$sock NIRULOGIN_THEME=$TMP/theme.toml NIRULOGIN_USER=alice \
    NIRULOGIN_LAYOUTS=se,us NIRULOGIN_SESSION=/bin/true \
    "$BIN" > "$OUT/greeter-$style.log" 2>&1 &
  app=$!; PIDS="$PIDS $app"
  sleep 3
  alive "$app" || fail "$style: the greeter did not start"
  [ "$(cat "$KB_LOG")" = 'start keyboard greeter --minutes 9' ] || fail "$style: keyboard helper: $(cat "$KB_LOG")"
  shot "$style-start"

  # Wrong password: an error, still running, no session started.
  xdotool type --delay 60 wrong; key Return; sleep 1
  alive "$app" || fail "$style: the greeter exited after a wrong password"
  shot "$style-failed"
  grep -q '"start_session"' "$log" && fail "$style: a session started after a wrong password"

  key F2
  shot "$style-layout"
  # Password -> Layout -> Power off: open, look, cancel.
  key Tab; key Tab; key Return
  shot "$style-poweroff-dialog"
  key Escape
  # Power off -> Restart: open, move to Restart, cancel with Escape.
  key Tab; key Return; key Tab
  shot "$style-restart-dialog"
  key Escape
  alive "$app" || fail "$style: the greeter exited in the power dialog"
  key Caps_Lock; shot "$style-capslock"; key Caps_Lock

  # Measure idle CPU before signing in (after the intro has settled).
  sleep 2
  t0=$(cpu_ticks "$app"); sleep "$CPU_SECONDS"; t1=$(cpu_ticks "$app")
  hz=$(getconf CLK_TCK)
  awk -v s="$style" -v d=$((t1 - t0)) -v hz="$hz" -v n="$CPU_SECONDS" \
    'BEGIN { printf "%s %.2f%% cpu (%d ticks in %d s)\n", s, 100 * d / hz / n, d, n }' >> "$OUT/cpu.txt"

  # Restart -> Username -> Password. F1 shows the key help, which takes
  # every key while it is up ('x' is not typed) until Esc closes it (the
  # password is not cleared by that Esc either).
  key Tab; key Tab
  key F1
  shot "$style-help"
  alive "$app" || fail "$style: the greeter exited with the help up"
  xdotool type --delay 60 x; key Escape
  # Then the right password, with a '?' typed and taken out again: '?'
  # types into the field (it does not open the help).
  xdotool type --delay 60 'righ?'; key BackSpace; xdotool type --delay 60 t
  key Return
  i=0
  while alive "$app" && [ $i -lt 20 ]; do sleep 0.5; i=$((i + 1)); done
  alive "$app" && fail "$style: the greeter did not exit after Success"
  wait "$app" || fail "$style: the greeter exited with an error"
  grep -q '"create_session", "username": "alice"' "$log" || fail "$style: no create_session"
  grep -q '"type": "start_session"' "$log" || fail "$style: no start_session"
  grep -q 'NIRULOGIN_LAYOUT=us\|XKB_DEFAULT_LAYOUT=us' "$log" ||
    echo "note: $style: the start_session env does not name the switched layout" >&2
  [ "$(grep -c '"type": "connect"' "$log")" = 2 ] || fail "$style: expected two greetd conversations"
  [ "$(tail -n 1 "$KB_LOG")" = term ] || fail "$style: the keyboard helper was not stopped: $(cat "$KB_LOG")"
  : > "$KB_LOG"

  # The preview never talks to greetd, even with GREETD_SOCK set.
  : > "$log"
  GREETD_SOCK=$sock NIRULOGIN_THEME=$TMP/theme.toml NIRULOGIN_USER=alice \
    "$BIN" --preview --size 1280x800 > "$OUT/preview-$style.log" 2>&1 &
  prev=$!; PIDS="$PIDS $prev"
  sleep 2.5
  alive "$prev" || fail "$style: the preview did not start"
  win=$(xdotool search --name "NIRULOGIN preview: $style" | head -n 1)
  [ -n "$win" ] || fail "$style: no preview window"
  xdotool windowfocus --sync "$win" 2>/dev/null || :
  xdotool type --window "$win" --delay 60 right; xdotool key --window "$win" Return; sleep 1
  key Tab; key Tab; key Return; key Tab; key Return; sleep 1
  shot "$style-preview"
  alive "$prev" || fail "$style: the preview exited"
  [ -s "$log" ] && fail "$style: the preview talked to greetd"
  [ -s "$KB_LOG" ] && fail "$style: the preview started the keyboard helper"
  kill "$prev" "$fake" "$xvfb" 2>/dev/null || :
  wait "$prev" "$fake" "$xvfb" 2>/dev/null || :
  echo "ok: $style"
done
cat "$OUT/cpu.txt"
echo "PASS"
