#!/bin/bash
# Packs the built MiniPomo.app into the double-click installer .dmg.
# Tauri's own .dmg step isn't used: it lays the window out by driving Finder,
# which it skips on CI, and it can't make a window without the Applications link.
set -euo pipefail
cd "$(dirname "$0")/.."

bundle="$PWD/target/release/bundle"
app="$bundle/macos/MiniPomo.app"
version=$(/usr/libexec/PlistBuddy -c "Print CFBundleShortVersionString" "$app/Contents/Info.plist")
case "$(uname -m)" in
  arm64) arch=aarch64 ;;
  *) arch=x64 ;;
esac
dmg="$bundle/dmg/MiniPomo_${version}_${arch}.dmg"

venv="$PWD/target/dmg-venv"
python3 -m venv "$venv"
"$venv/bin/pip" install --quiet --requirement dmg/requirements.txt

mkdir -p "$bundle/dmg"
rm -f "$dmg"
"$venv/bin/dmgbuild" \
  -s dmg/settings.py \
  -D app="$app" \
  -D volume_icon="$PWD/icons/icon.icns" \
  -D background="$PWD/dmg/background.png" \
  MiniPomo "$dmg"
echo "Built $dmg"
