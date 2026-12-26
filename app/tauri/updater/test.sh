#!/bin/bash
# Runs a real in-app update from a local server: an old build finds, downloads
# and installs the current one, and reopens. It uses a throwaway key and
# replaces /Applications/MiniPomo.app, so it only runs on CI.
set -euo pipefail
[ "${CI:-}" = "true" ] || { echo "This test only runs on CI."; exit 1; }
cd "$(dirname "$0")/.."

built=target/release/bundle/macos/MiniPomo.app
installed=/Applications/MiniPomo.app
shots="$PWD/target/dmg-test"
work=$(mktemp -d)
port=8765
mkdir -p "$shots" "$work/site" "$work/new"

version_of() { /usr/libexec/PlistBuddy -c "Print CFBundleShortVersionString" "$1/Contents/Info.plist"; }
running() { pgrep -f "^$installed/Contents/MacOS/minipomo" | grep -c . || true; }
one_running() { [ "$(running)" = 1 ]; }
none_running() { [ "$(running)" = 0 ]; }
fail() {
  echo "FAIL: $1"
  cat "$work"/*.log || true
  screencapture -x "$shots/update-failure.png" || true
  exit 1
}
wait_for() {
  local what=$1
  shift
  for _ in $(seq 60); do
    if "$@"; then echo "ok: $what"; return; fi
    sleep 0.5
  done
  fail "$what"
}
quit_app() { osascript -e 'tell application id "com.ptahsohn.minipomo" to quit'; wait_for "quits" none_running; }

ditto "$built" "$work/new/MiniPomo.app"
new=$(version_of "$work/new/MiniPomo.app")

echo "== Packing $new with a throwaway key"
(cd ../.. && yarn --silent tauri signer generate --ci -w "$work/key" -p test >/dev/null)
TAURI_SIGNING_PRIVATE_KEY=$(cat "$work/key") TAURI_SIGNING_PRIVATE_KEY_PASSWORD=test \
  PUBKEY=$(cat "$work/key.pub") ./updater/pack.sh "$work/new/MiniPomo.app" "$work/site" "http://127.0.0.1:$port"

echo "== Building an old version that updates by itself"
cat >"$work/old.json" <<JSON
{
  "version": "0.0.1",
  "build": { "beforeBuildCommand": "" },
  "plugins": { "updater": {
    "pubkey": "$(cat "$work/key.pub")",
    "endpoints": ["http://127.0.0.1:$port/latest.json"],
    "dangerousInsecureTransportProtocol": true
  } }
}
JSON
(cd ../.. && yarn --silent tauri build --bundles app --features update-test --config "$work/old.json")
rm -rf "$installed"
ditto "$built" "$installed"
# Leave the build folder as it was found.
rm -rf "$built"
ditto "$work/new/MiniPomo.app" "$built"
[ "$(version_of "$installed")" = 0.0.1 ] || fail "the old version was not built"

(cd "$work/site" && exec python3 -m http.server "$port" --bind 127.0.0.1) >"$work/server.log" 2>&1 &
server=$!
trap 'kill $server' EXIT
archive=$(ls "$work"/site/*.tar.gz)

echo "== A download that was tampered with"
cp "$archive" "$work/good"
printf x >>"$archive"
"$installed/Contents/MacOS/minipomo" >"$work/tampered.log" 2>&1 &
refused() { grep -q "DownloadFailed" "$work/tampered.log"; }
wait_for "is refused" refused
[ "$(version_of "$installed")" = 0.0.1 ] || fail "a tampered update was installed"
one_running || fail "the old version should still be running"
quit_app
cp "$work/good" "$archive"

echo "== A good download"
"$installed/Contents/MacOS/minipomo" >"$work/update.log" 2>&1 &
old=$!
is_new() { [ "$(version_of "$installed")" = "$new" ]; }
restarted() { one_running && ! pgrep -f "^$installed/Contents/MacOS/minipomo" | grep -qx "$old"; }
wait_for "is installed" is_new
wait_for "opens the new version" restarted
codesign --verify --deep --strict "$installed" || fail "the updated app's signature is broken"
xattr "$installed" | grep -q com.apple.quarantine && fail "the updated app is quarantined"
sleep 4
one_running || fail "the new version did not stay open"
screencapture -x "$shots/whats-new.png"
quit_app
echo "== The updated app opens normally"
open "$installed"
wait_for "opens" one_running
quit_app
echo "All update checks passed."
