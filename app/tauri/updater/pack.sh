#!/bin/bash
# Packs a built MiniPomo.app for in-app updates: a signed archive, and the
# latest.json that installed copies look at.
#   pack.sh <MiniPomo.app> <output folder> <address the archive is served from>
# Needs TAURI_SIGNING_PRIVATE_KEY and TAURI_SIGNING_PRIVATE_KEY_PASSWORD, and
# checks the result against the public key in tauri.conf.json (or $PUBKEY).
set -euo pipefail
app=$1 out=$2 address=${3%/}
here="$(cd "$(dirname "$0")" && pwd)"
[ -n "${TAURI_SIGNING_PRIVATE_KEY:-}" ] || { echo "TAURI_SIGNING_PRIVATE_KEY is not set."; exit 1; }

version=${VERSION:-$(/usr/libexec/PlistBuddy -c "Print CFBundleShortVersionString" "$app/Contents/Info.plist")}
name="MiniPomo_${version}_aarch64.app.tar.gz"
mkdir -p "$out"
archive="$(cd "$out" && pwd)/$name"
# Without this, tar adds "._" files that break the app's signature.
COPYFILE_DISABLE=1 tar --format ustar -czf "$archive" -C "$(dirname "$app")" "$(basename "$app")"

(cd "$here/../../.." && yarn --silent tauri signer sign "$archive" >/dev/null)
node "$here/manifest.js" "$archive" "$version" "$address/$name" "$out/latest.json"
rm "$archive.sig"
echo "Packed $name"
