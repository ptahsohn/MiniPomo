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

# dmgbuild needs Python 3.10, and the one that comes with Xcode is older.
python=""
for candidate in python3 python3.14 python3.13 python3.12 python3.11 python3.10; do
  if "$candidate" -c 'import sys; sys.exit(sys.version_info < (3, 10))' 2>/dev/null; then
    python=$candidate
    break
  fi
done
[ -n "$python" ] || { echo "Building the .dmg needs Python 3.10 or later: brew install python"; exit 1; }

venv="$PWD/target/dmg-venv"
"$python" -m venv --clear "$venv"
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
