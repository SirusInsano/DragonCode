#!/usr/bin/env bash
# Packages the Linux x64 build of DragonCode for both the in-place updater and manual installs.
#
#   script/package-dragoncode-linux.sh <dist/rune folder> <output folder>
#
# Input is what `script/build-rune.ts --profile release-thin --out dist/rune --release` staged on
# Linux: opencode-desktop, opencode-cli + .version, resources/ and agents/.
#
# Output: opencode-rune-linux-x64.tar.zst with the unpacked-install layout the updater expects:
#   bin/opencode                         the desktop binary (updater package name on stable)
#   bin/agents/*.md                      bundled AGENTS.md presets (read beside the exe)
#   bin/resources/bin/wireproxy-linux-x64, resources/provider-profile.json
#   share/opencode/opencode-cli + .version
#   share/icons/hicolor/<size>x<size>/apps/dragoncode.png
set -euo pipefail

src=${1:?usage: package-dragoncode-linux.sh <dist/rune> <out>}
out=${2:?usage: package-dragoncode-linux.sh <dist/rune> <out>}
version=${OPENCODE_RUNE_VERSION:?Set OPENCODE_RUNE_VERSION}
root=$(cd "$(dirname "$0")/.." && pwd)
src=$(cd "$src" && pwd)
mkdir -p "$out"
out=$(cd "$out" && pwd)

for f in opencode-desktop opencode-cli opencode-cli.version; do
  [ -f "$src/$f" ] || { echo "missing $src/$f" >&2; exit 1; }
done
[ "$("$src/opencode-desktop" --version)" = "opencode-rune $version (stable)" ] || {
  echo "opencode-desktop --version does not report opencode-rune $version (stable)" >&2
  exit 1
}

work=$(mktemp -d "${TMPDIR:-/tmp}/dragoncode-linux-pack.XXXXXX")
trap 'rm -rf "$work"' EXIT
stage="$work/root"
mkdir -p "$stage/bin" "$stage/share/opencode"

install -m 0755 "$src/opencode-desktop" "$stage/bin/opencode"
install -m 0755 "$src/opencode-cli" "$stage/share/opencode/opencode-cli"
install -m 0644 "$src/opencode-cli.version" "$stage/share/opencode/opencode-cli.version"
if [ -d "$src/agents" ]; then
  cp -R "$src/agents" "$stage/bin/agents"
fi
if [ -d "$src/resources" ]; then
  cp -R "$src/resources" "$stage/bin/resources"
  find "$stage/bin/resources" -type f -name 'wireproxy-*' -exec chmod 0755 {} +
fi

icons="$root/packages/desktop/apps/desktop/assets/icon-prod"
for size in 16 22 24 32 48 64 128 256; do
  install -Dm0644 "$icons/linux/$size.png" "$stage/share/icons/hicolor/${size}x${size}/apps/dragoncode.png"
done
install -Dm0644 "$icons/art-512.png" "$stage/share/icons/hicolor/512x512/apps/dragoncode.png"
install -Dm0644 "$root/LICENSE" "$stage/share/doc/dragoncode/LICENSE"
install -Dm0644 "$root/packages/desktop/THIRD_PARTY_NOTICES.md" "$stage/share/doc/dragoncode/THIRD_PARTY_NOTICES.md"

find "$stage" -type d -exec chmod 0755 {} +
archive="$out/opencode-rune-linux-x64.tar.zst"
rm -f "$archive"
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-0}
LC_ALL=C tar --format=ustar --sort=name --owner=0 --group=0 --numeric-owner \
  --mtime="@${SOURCE_DATE_EPOCH}" -C "$stage" -cf - bin share \
  | zstd -f -T0 -19 -q -o "$archive"
echo "packed $archive ($(du -h "$archive" | cut -f1))"
