#!/bin/bash
# Installs MiniPomo from its .dmg the way a person does and checks the result.
# It replaces /Applications/MiniPomo.app, so it only runs on CI.
set -euo pipefail
[ "${CI:-}" = "true" ] || { echo "This test only runs on CI."; exit 1; }
cd "$(dirname "$0")/.."

dmg=$(ls target/release/bundle/dmg/*.dmg)
volume=/Volumes/MiniPomo
installed=/Applications/MiniPomo.app
plist="$installed/Contents/Info.plist"
shots="$PWD/target/dmg-test"
mkdir -p "$shots"

version_of() { /usr/libexec/PlistBuddy -c "Print CFBundleShortVersionString" "$1/Contents/Info.plist"; }
running() { pgrep -f "^$installed/Contents/MacOS/" | grep -c . || true; }
running_anywhere() { pgrep -f "MiniPomo.app/Contents/MacOS/minipomo" | grep -c . || true; }

fail() {
  echo "FAIL: $1"
  pgrep -fl MiniPomo || true
  [ ! -f "$shots/click.log" ] || describe_dialog
  screencapture -x "$shots/failure.png" || true
  exit 1
}

# wait_for "what should happen" command...
wait_for() {
  local what=$1
  shift
  for _ in $(seq 60); do
    if "$@"; then echo "ok: $what"; return; fi
    sleep 0.5
  done
  fail "$what"
}

one_installed_copy_running() { [ "$(running)" = 1 ] && [ "$(running_anywhere)" = 1 ]; }
nothing_running() { [ "$(running_anywhere)" = 0 ]; }
quit_app() { osascript -e 'tell application id "com.ptahsohn.minipomo" to quit'; wait_for "quits" nothing_running; }

# The colour (blue, green, red) at a point of the window screenshot.
pixel() {
  sips -s format bmp -c 1 1 --cropOffset "$2" "$1" "$shots/window.png" --out "$shots/pixel.bmp" >/dev/null
  tail -c 4 "$shots/pixel.bmp" | xxd -p
}

# Marks the installed copy as an old version.
make_old() {
  /usr/libexec/PlistBuddy -c "Set CFBundleShortVersionString 1.0.0" "$plist"
  codesign --force --deep --sign - "$installed"
}
is_current() { [ "$(version_of "$installed")" = "$current" ]; }
# The copy running from the .dmg, which is the one that shows the dialog.
dialog_pid() { pgrep -f "MiniPomo.app/Contents/MacOS/minipomo" | grep -vxF "$(pgrep -f "^$installed/Contents/MacOS/")"; }
click_update() {
  osascript -e "tell application \"System Events\" to click button \"Update\" of window 1 of (first process whose unix id is $(dialog_pid))" >"$shots/click.log" 2>&1
}
describe_dialog() {
  swift - "$(dialog_pid)" <<'SWIFT' || true
import CoreGraphics
import Foundation
let windows = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as! [[String: Any]]
for w in windows where "\(w[kCGWindowOwnerPID as String]!)" == CommandLine.arguments[1] {
  print("window", w[kCGWindowBounds as String]!, "on screen:", w[kCGWindowIsOnscreen as String] ?? false)
}
SWIFT
  cat "$shots/click.log" || true
  osascript -e 'tell application "System Events" to get {name, unix id} of (first process whose frontmost is true)' || true
  osascript -e "tell application \"System Events\" to get entire contents of (first process whose unix id is $(dialog_pid))" || true
}

rm -rf "$installed"
# Mark the .dmg as a download the person has already approved.
xattr -w com.apple.quarantine "00c1;00000000;Safari;" "$dmg"
hdiutil attach "$dmg" -noautoopen
current=$(version_of "$volume/MiniPomo.app")

echo "== The installer window"
osascript -e 'tell application "Finder" to activate' -e 'tell application "Finder" to open disk "MiniPomo"'
sleep 4
screencapture -x "$shots/window.png"
sips -g pixelWidth -g pixelHeight "$shots/window.png"
layout=$(osascript <<'APPLESCRIPT'
tell application "Finder"
  set w to container window of disk "MiniPomo"
  set o to icon view options of w
  set p to position of item "MiniPomo.app" of disk "MiniPomo"
  set b to bounds of w
  return "icon " & item 1 of p & "," & item 2 of p & " size " & icon size of o & " window " & ((item 3 of b) - (item 1 of b)) & "x" & ((item 4 of b) - (item 2 of b))
end tell
APPLESCRIPT
) || fail "could not read the window layout"
echo "$layout"
[[ "$layout" == "icon 320,150 size 128 window 640x"* ]] || fail "window layout"
[ -f "$volume/.background.tiff" ] || fail "background picture is missing"
# Check on screen that Finder drew the picture. The dark half of the icon is
# sampled too, to show that the samples land where they should.
icon_colour=$(pixel 502 338) glow_colour=$(pixel 430 338)
echo "icon $icon_colour, glow $glow_colour, paper $(pixel 220 420), desktop $(pixel 60 600)"
[[ "$glow_colour" != ffffff* ]] || fail "Finder did not draw the background picture"
[ -e "$volume/Applications" ] && fail "the .dmg should have no Applications link"

echo "== First install"
open "$volume/MiniPomo.app"
wait_for "installs and opens the installed copy" one_installed_copy_running
codesign --verify --deep --strict "$installed" || fail "signature"
xattr "$installed" | grep -q com.apple.quarantine && fail "the installed copy is still quarantined"
[ -f "$installed/Contents/Resources/LICENSE" ] || fail "LICENSE is missing from the app"

echo "== Opening the .dmg copy again"
open -n "$volume/MiniPomo.app"
sleep 5
one_installed_copy_running || fail "should bring the running copy forward, not start another"

echo "== Updating a copy that isn't running"
quit_app
make_old
open -n "$volume/MiniPomo.app"
wait_for "updates" is_current
wait_for "opens the updated copy" one_installed_copy_running

echo "== Updating a copy that is running"
quit_app
make_old
open "$installed"
wait_for "old copy runs" one_installed_copy_running
open -n "$volume/MiniPomo.app"
sleep 3
screencapture -x "$shots/update.png"
[ "$(version_of "$installed")" = 1.0.0 ] || fail "should ask before replacing a running app"
wait_for "asks first" click_update
wait_for "updates" is_current
wait_for "opens the updated copy" one_installed_copy_running

[ "$(find /Applications -maxdepth 1 -name '.MiniPomo-*' | grep -c .)" = 0 ] || fail "left temporary files behind"
quit_app
hdiutil detach "$volume"
echo "All installer checks passed."
