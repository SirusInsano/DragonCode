#!/bin/sh
# DragonCode for Linux installer.
#
# Downloads the latest DragonCode Linux build and installs it into the folder you choose:
#
#   curl -fsSL https://github.com/SirusInsano/DragonCode/releases/latest/download/install-linux.sh | sh
#   sh install-linux.sh --dir "$HOME/Apps/DragonCode"
#   sh install-linux.sh --archive ./opencode-rune-linux-x64.tar.zst --dir /opt/dragoncode
#
# Options:
#   --dir DIR       install folder (default: $DRAGONCODE_DIR or ~/.local/share/DragonCode)
#   --archive FILE  use a downloaded opencode-rune-linux-x64.tar.zst instead of downloading
#   --version VER   release version to download, e.g. 2.71.0 (default: latest)
#   --no-desktop    skip the application menu entry and icon
#   -h, --help      show this help
set -eu

REPO="SirusInsano/DragonCode"
VERSION="${DRAGONCODE_VERSION:-latest}"
DIR="${DRAGONCODE_DIR:-}"
ARCHIVE=""
DESKTOP=1

say() { printf '%s\n' "$*"; }
fail() { printf 'DragonCode installer: %s\n' "$*" >&2; exit 1; }

usage() {
  sed -n '2,17p' "$0" | sed 's/^# \{0,1\}//'
}

while [ $# -gt 0 ]; do
  case "$1" in
    --dir)
      [ $# -ge 2 ] || fail "--dir needs a folder"
      DIR="$2"
      shift 2
      ;;
    --dir=*) DIR="${1#--dir=}"; shift ;;
    --archive)
      [ $# -ge 2 ] || fail "--archive needs a file"
      ARCHIVE="$2"
      shift 2
      ;;
    --archive=*) ARCHIVE="${1#--archive=}"; shift ;;
    --version)
      [ $# -ge 2 ] || fail "--version needs a value"
      VERSION="$2"
      shift 2
      ;;
    --version=*) VERSION="${1#--version=}"; shift ;;
    --no-desktop) DESKTOP=0; shift ;;
    -h|--help) usage; exit 0 ;;
    *) fail "unknown option: $1 (try --help)" ;;
  esac
done

[ "$(uname -s)" = "Linux" ] || fail "this installer is for Linux (use Install DragonCode.command on macOS)"
case "$(uname -m)" in
  x86_64|amd64) arch_dir="x86_64-linux-gnu" ;;
  *) fail "unsupported CPU: $(uname -m) (only x86_64 Linux builds are published)" ;;
esac

if [ -z "$DIR" ]; then
  DIR="$HOME/.local/share/DragonCode"
fi
case "$DIR" in
  "~") DIR="$HOME" ;;
  "~/"*) DIR="$HOME/${DIR#\~/}" ;;
esac
case "$DIR" in
  /*) ;;
  *) DIR="$(pwd)/$DIR" ;;
esac
# Refuse a few places that would break the app or the updater.
case "$DIR" in
  /|/usr|/usr/local|/opt|/bin|/etc|/var|/tmp|"$HOME") fail "refusing to install directly into $DIR (pick a subfolder)" ;;
esac
if [ -e "$DIR" ] && [ ! -d "$DIR" ]; then
  fail "$DIR exists and is not a folder"
fi

if [ -z "$ARCHIVE" ]; then
  if command -v curl >/dev/null 2>&1; then
    fetch() { curl -fsSL --retry 3 --retry-delay 2 -o "$2" "$1"; }
  elif command -v wget >/dev/null 2>&1; then
    fetch() { wget -qO "$2" "$1"; }
  else
    fail "curl or wget is required to download DragonCode"
  fi
  if [ "$VERSION" = "latest" ]; then
    url="https://github.com/$REPO/releases/latest/download/opencode-rune-linux-x64.tar.zst"
  else
    url="https://github.com/$REPO/releases/download/v${VERSION#v}/opencode-rune-linux-x64.tar.zst"
  fi
  tmp=$(mktemp -d "${TMPDIR:-/tmp}/dragoncode-install.XXXXXX")
  trap 'rm -rf "$tmp"' EXIT INT TERM
  say "Downloading $url"
  fetch "$url" "$tmp/payload.tar.zst" || fail "download failed: $url"
  ARCHIVE="$tmp/payload.tar.zst"
else
  [ -f "$ARCHIVE" ] || fail "archive not found: $ARCHIVE"
  ARCHIVE="$(cd "$(dirname "$ARCHIVE")" && pwd)/$(basename "$ARCHIVE")"
  tmp=$(mktemp -d "${TMPDIR:-/tmp}/dragoncode-install.XXXXXX")
  trap 'rm -rf "$tmp"' EXIT INT TERM
fi

if ! tar --zstd -tf "$ARCHIVE" >/dev/null 2>&1; then
  fail "zstd is required to unpack the archive (install it first: sudo apt install zstd / sudo dnf install zstd / sudo pacman -S zstd)"
fi
mkdir -p "$tmp/extracted"
tar --zstd -xf "$ARCHIVE" -C "$tmp/extracted"
payload="$tmp/extracted"
if [ ! -f "$payload/bin/opencode" ]; then
  # Tolerate archives packed with a single top-level folder.
  nested="$(find "$payload" -mindepth 1 -maxdepth 1 -type d | head -n 1)"
  [ -n "$nested" ] && [ -f "$nested/bin/opencode" ] && payload="$nested"
fi
[ -f "$payload/bin/opencode" ] || fail "the archive has no bin/opencode; it is not a DragonCode build"

say "Installing DragonCode into $DIR"
mkdir -p "$DIR"
# Keep a running copy from blocking the file swap; the updater does the same on exit.
pkill -f "$DIR/bin/opencode" 2>/dev/null || true
rm -rf "$DIR/bin" "$DIR/share"
cp -R "$payload/bin" "$DIR/bin"
cp -R "$payload/share" "$DIR/share"
chmod 0755 "$DIR/bin/opencode" "$DIR/share/opencode/opencode-cli" 2>/dev/null || true
if [ -f "$DIR/bin/resources/bin/wireproxy-linux-x64" ]; then
  chmod 0755 "$DIR/bin/resources/bin/wireproxy-linux-x64"
fi

# The updater's in-place receipt: <root>/bin/opencode + <root>/install.json (schema 1).
installed_at="$(date +%s)"
cat > "$DIR/install.json" <<EOF
{
  "schema": 1,
  "channel": "stable",
  "installed_at": $installed_at,
  "xdg_registered": false,
  "installed_icons": []
}
EOF
chmod 0644 "$DIR/install.json"

mkdir -p "$HOME/.local/bin"
ln -sf "$DIR/bin/opencode" "$HOME/.local/bin/dragoncode"
if [ "$DESKTOP" = 1 ]; then
  data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
  mkdir -p "$data_home/applications"
  if [ -f "$DIR/share/icons/hicolor/512x512/apps/dragoncode.png" ]; then
    for size in 16 22 24 32 48 64 128 256 512; do
      src="$DIR/share/icons/hicolor/${size}x${size}/apps/dragoncode.png"
      if [ -f "$src" ]; then
        mkdir -p "$data_home/icons/hicolor/${size}x${size}/apps"
        cp "$src" "$data_home/icons/hicolor/${size}x${size}/apps/dragoncode.png"
      fi
    done
  fi
  cat > "$data_home/applications/dragoncode.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=DragonCode
Comment=AI coding agent desktop
Exec="$DIR/bin/opencode" %u
Icon=dragoncode
Terminal=false
Categories=Development;
MimeType=x-scheme-handler/opencode;
StartupWMClass=ai.opencode.desktop
EOF
  chmod 0644 "$data_home/applications/dragoncode.desktop"
  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$data_home/applications" >/dev/null 2>&1 || true
fi

say ""
say "DragonCode $VERSION installed in $DIR"
say "Start it with:  $DIR/bin/opencode"
say "or from the application menu (also linked as ~/.local/bin/dragoncode)."
