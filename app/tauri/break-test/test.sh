#!/bin/bash
# Starts breaks in the built app, with "Fullscreen Break" and "Strict Mode" on,
# and checks that its window covers the screen and is put back afterwards.
# It changes the app's saved settings, so it only runs on CI.
set -euo pipefail
[ "${CI:-}" = "true" ] || { echo "This test only runs on CI."; exit 1; }
cd "$(dirname "$0")/.."

app="$PWD/target/release/bundle/macos/MiniPomo.app"
shots="$PWD/target/dmg-test"
work=$(mktemp -d)
mkdir -p "$shots"
swiftc break-test/window.swift -o "$work/window"

pid() { pgrep -f "^$app/Contents/MacOS/minipomo" || true; }
running() { [ -n "$(pid)" ]; }
not_running() { [ -z "$(pid)" ]; }
window() { "$work/window" "$(pid)"; }
window_is() { [ "$(window)" = "$1" ]; }
fail() {
  echo "FAIL: $1 (window: $(window || true))"
  screencapture -x "$shots/break-failure.png" || true
  exit 1
}
wait_for() {
  local what=$1
  shift
  for _ in $(seq 40); do
    if "$@"; then echo "ok: $what"; return; fi
    sleep 0.5
  done
  fail "$what"
}
quit_app() { osascript -e 'tell application id "com.ptahsohn.minipomo" to quit'; wait_for "quits" not_running; }
# Option+Shift and a key, given by its key code.
press() { osascript -e "tell application \"System Events\" to key code $1 using {option down, shift down}"; }
hide_window() { press 4; }  # H, the default
skip_phase() { press 40; }  # K, set below

storage() { find "$HOME/Library/WebKit" -name localstorage.sqlite3 -path '*minipomo*' 2>/dev/null | head -1; }
saved_state() { [ -n "$(storage)" ] && [ -n "$(sqlite3 "$(storage)" "select key from ItemTable where key='state'")" ]; }

echo "== Turning the settings on"
open "$app"
wait_for "opens" running
wait_for "saves its settings" saved_state
sleep 2
quit_app
python3 - "$(storage)" <<'PY'
import json, sqlite3, sys
db = sqlite3.connect(sys.argv[1])
raw = db.execute("select value from ItemTable where key='state'").fetchone()[0]
state = json.loads(raw.decode("utf-16-le") if isinstance(raw, bytes) else raw)
state["settings"].update(enableFullscreenBreak=True, enableStrictMode=True)
state["settings"]["globalShortcuts"]["skipPhase"] = "Alt+Shift+K"
db.execute("update ItemTable set value=? where key='state'", (json.dumps(state).encode("utf-16-le"),))
db.commit()
PY
open "$app"
wait_for "opens again" running
sleep 5
before=$(window)
echo "window: $before"
[[ "$before" == *x* ]] || fail "the window should be open"

echo "== A break with the window open"
skip_phase
wait_for "covers the screen" window_is covers
sleep 1
screencapture -x "$shots/break-open.png"
skip_phase
wait_for "goes back to its old size" window_is "$before"

echo "== A break with the app in the menu bar"
hide_window
wait_for "hides" window_is none
skip_phase
wait_for "covers the screen" window_is covers
sleep 1
screencapture -x "$shots/break-hidden.png"
skip_phase
wait_for "hides again" window_is none

echo "== A break over another app in full screen"
open -a TextEdit "$PWD/../../LICENSE"
text_edit_full_screen() {
  osascript -e 'tell application "System Events" to tell process "TextEdit" to set value of attribute "AXFullScreen" of window 1 to true' 2>/dev/null
}
# Its window can take a while to open on a busy Mac.
wait_for "TextEdit goes full screen" text_edit_full_screen
sleep 3
skip_phase
wait_for "covers the screen" window_is covers
sleep 1
screencapture -x "$shots/break-over-full-screen.png"
skip_phase
wait_for "hides again" window_is none
osascript -e 'tell application "TextEdit" to quit'

echo "== The window comes back as it was"
sleep 2
open "$app"
wait_for "opens at its old size" window_is "$before"
quit_app
rm -rf "$HOME/Library/Application Support/com.ptahsohn.minipomo" "$HOME"/Library/WebKit/*minipomo*
echo "All break checks passed."
