#!/bin/bash
# DragonCode for macOS installer. Double-click this file after unzipping DragonCode.
# It copies DragonCode.app into the folder you choose (default: ~/Applications), removes the
# download quarantine flag and opens the app.
#
# Non-interactive use:
#   ./Install\ DragonCode.command --dir "$HOME/Applications"
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
APP="$HERE/DragonCode.app"
DEST="${DRAGONCODE_DIR:-$HOME/Applications}"
CHOSE_DIR=0

while [ $# -gt 0 ]; do
  case "$1" in
    --dir) DEST="${2:?--dir needs a folder}"; CHOSE_DIR=1; shift 2 ;;
    --dir=*) DEST="${1#--dir=}"; CHOSE_DIR=1; shift ;;
    -h|--help) echo "usage: Install DragonCode.command [--dir FOLDER]"; exit 0 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
done

if [ ! -d "$APP" ]; then
  echo "DragonCode.app was not found beside this installer." >&2
  echo "Unzip the whole DragonCode download first, then run Install DragonCode.command." >&2
  exit 1
fi

if [ -t 0 ] && [ "$CHOSE_DIR" = 0 ] && [ -z "${DRAGONCODE_DIR:-}" ]; then
  printf 'Install DragonCode into which folder? [%s]: ' "$DEST"
  read -r answer || true
  if [ -n "${answer:-}" ]; then
    DEST="$answer"
  fi
fi

case "$DEST" in
  "~") DEST="$HOME" ;;
  "~/"*) DEST="$HOME/${DEST#\~/}" ;;
esac
case "$DEST" in
  /*) ;;
  *) DEST="$(pwd)/$DEST" ;;
esac
if [ "$DEST" = "/" ] || [ "$DEST" = "/Applications" ]; then
  # /Applications needs an administrator; the app installs and updates without one elsewhere.
  echo "Choose a folder your account owns, such as ~/Applications or ~/Apps/DragonCode." >&2
  exit 1
fi

echo "Installing DragonCode into $DEST"
mkdir -p "$DEST"
rm -rf "$DEST/DragonCode.app"
# ditto keeps symlinks, permissions and the ad-hoc signature intact.
/usr/bin/ditto "$APP" "$DEST/DragonCode.app"
# Builds from this repository are ad-hoc signed (no Apple Developer ID); clear the download flag.
/usr/bin/xattr -dr com.apple.quarantine "$DEST/DragonCode.app" 2>/dev/null || true

if /usr/bin/codesign --verify --deep --strict "$DEST/DragonCode.app" 2>/dev/null; then
  echo "Signature verified (ad-hoc)."
else
  echo "Warning: code signature check failed; the app may still run but updates will refuse it." >&2
fi

VERSION="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$DEST/DragonCode.app/Contents/Info.plist" 2>/dev/null || echo '?')"
echo ""
echo "DragonCode $VERSION installed in $DEST"
if [ -t 0 ]; then
  printf 'Open DragonCode now? [Y/n]: '
  read -r open_now || true
  case "${open_now:-y}" in
    n|N) ;;
    *) /usr/bin/open "$DEST/DragonCode.app" ;;
  esac
fi
