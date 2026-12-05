#!/bin/sh
# Install the latest repo-brief prebuilt binary from GitHub Releases.
# Usage: curl -fsSL https://raw.githubusercontent.com/left-try/repo-brief/main/scripts/install.sh | sh
set -eu

REPO="left-try/repo-brief"
PREFIX="${REPO_BRIEF_INSTALL_PREFIX:-$HOME/.local/bin}"

need() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "error: need \`$1\` on PATH" >&2
    exit 1
  }
}

need curl
need tar
need uname
need mktemp

os="$(uname -s | tr '[:upper:]' '[:lower:]')"
arch="$(uname -m)"
case "$os-$arch" in
  linux-x86_64|linux-amd64)
    target="x86_64-unknown-linux-gnu"
    archive="tar.gz"
    ;;
  darwin-arm64|darwin-aarch64)
    target="aarch64-apple-darwin"
    archive="tar.gz"
    ;;
  *)
    echo "error: unsupported platform $os/$arch" >&2
    echo "hint: cargo install --git https://github.com/${REPO}.git --locked --bin repo-brief" >&2
    exit 1
    ;;
esac

tag="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | sed -n 's/.*"tag_name":[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
if [ -z "$tag" ]; then
  echo "error: could not resolve latest release tag" >&2
  exit 1
fi

asset="repo-brief-${target}.${archive}"
url="https://github.com/${REPO}/releases/download/${tag}/${asset}"
tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

echo "Downloading ${url}"
curl -fsSL "$url" -o "$tmpdir/$asset"
tar -xzf "$tmpdir/$asset" -C "$tmpdir"

bin=""
for candidate in \
  "$tmpdir/repo-brief-${target}/repo-brief" \
  "$tmpdir/repo-brief/repo-brief" \
  "$tmpdir/repo-brief"
do
  if [ -f "$candidate" ]; then
    bin="$candidate"
    break
  fi
done
if [ -z "$bin" ]; then
  echo "error: binary not found in archive" >&2
  exit 1
fi

mkdir -p "$PREFIX"
install -m 755 "$bin" "$PREFIX/repo-brief"
echo "Installed $PREFIX/repo-brief ($tag)"
case ":$PATH:" in
  *":$PREFIX:"*) ;;
  *)
    echo "Add to PATH: export PATH=\"$PREFIX:\$PATH\""
    ;;
esac
repo-brief --version 2>/dev/null || "$PREFIX/repo-brief" --version
