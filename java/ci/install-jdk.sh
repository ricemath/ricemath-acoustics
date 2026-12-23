#!/usr/bin/env bash
# Install Eclipse Temurin JDK 22 on a GitHub runner and put it first on PATH.
# No third-party action: the download link and its SHA-256 come from the same
# Adoptium release record, and the archive is checked before it is unpacked.
set -euo pipefail

case "$RUNNER_OS" in
  Linux) os=linux ;;
  macOS) os=mac ;;
  Windows) os=windows ;;
  *) echo "unknown runner OS: $RUNNER_OS" >&2; exit 1 ;;
esac
case "$RUNNER_ARCH" in
  X64) arch=x64 ;;
  ARM64) arch=aarch64 ;;
  *) echo "unknown runner architecture: $RUNNER_ARCH" >&2; exit 1 ;;
esac

record=$(curl -fsSL --retry 3 "https://api.adoptium.net/v3/assets/latest/22/hotspot?architecture=${arch}&image_type=jdk&os=${os}&vendor=eclipse")
link=$(printf '%s' "$record" | jq -r '.[0].binary.package.link')
sum=$(printf '%s' "$record" | jq -r '.[0].binary.package.checksum')
[ -n "$link" ] && [ "$link" != null ] && [ -n "$sum" ] && [ "$sum" != null ]

dest="${RUNNER_TEMP}/jdk22"
mkdir -p "$dest"
archive="${RUNNER_TEMP}/jdk22-archive"
curl -fsSL --retry 3 -o "$archive" "$link"
echo "$sum  $archive" > "${archive}.sha256"
if command -v sha256sum >/dev/null; then sha256sum -c "${archive}.sha256"; else shasum -a 256 -c "${archive}.sha256"; fi

if [ "$os" = windows ]; then
  python -m zipfile -e "$archive" "$dest"
else
  tar -xzf "$archive" -C "$dest"
fi

home=$(find "$dest" -mindepth 1 -maxdepth 1 -type d | head -n 1)
if [ "$os" = mac ]; then home="$home/Contents/Home"; fi
echo "JAVA_HOME=$home" >> "$GITHUB_ENV"
echo "$home/bin" >> "$GITHUB_PATH"
"$home/bin/java" -version
