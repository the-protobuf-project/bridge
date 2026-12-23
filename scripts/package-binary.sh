#!/bin/sh
# Copyright 2026 The Protobuf Project authors.
# SPDX-License-Identifier: Apache-2.0
#
# Builds protoc-gen-bridge for this machine, from Cargo.lock, and packs it for
# a release:
#
#   protoc-gen-bridge-VERSION-OS-ARCH.tar.gz          the plugin and the licence
#   protoc-gen-bridge-VERSION-OS-ARCH.tar.gz.sha256   its checksum
#
# OS is linux or macos, and ARCH is x86_64 or aarch64. The release workflow
# (.github/workflows/binaries.yaml) runs this on a machine of each kind.
#
#   scripts/package-binary.sh v0.2.0 [DIR]    DIR is where they are written (dist)
set -eu
cd "$(dirname "$0")/.."
version=$(printf '%s' "${1:-}" | sed 's/^v//')
out="${2:-dist}"
if [ -z "$version" ]; then
  echo "usage: scripts/package-binary.sh VERSION [DIR]" >&2
  exit 2
fi
case "$(uname -s)" in
  Linux) os=linux ;;
  Darwin) os=macos ;;
  *) echo "unsupported system: $(uname -s)" >&2; exit 1 ;;
esac
case "$(uname -m)" in
  x86_64 | amd64) arch=x86_64 ;;
  aarch64 | arm64) arch=aarch64 ;;
  *) echo "unsupported machine: $(uname -m)" >&2; exit 1 ;;
esac
name="protoc-gen-bridge-$version-$os-$arch"

cargo build --release --locked --manifest-path protoc-gen-bridge/Cargo.toml
target="${CARGO_TARGET_DIR:-protoc-gen-bridge/target}"

mkdir -p "$out"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir "$stage/$name"
cp "$target/release/protoc-gen-bridge" LICENSE "$stage/$name/"
tar -C "$stage" -cf - "$name" | gzip -n > "$out/$name.tar.gz"
(
  cd "$out"
  # The format of sha256sum: the hash, two spaces, the name.
  if command -v shasum > /dev/null; then
    shasum -a 256 "$name.tar.gz" > "$name.tar.gz.sha256"
  else
    sha256sum "$name.tar.gz" > "$name.tar.gz.sha256"
  fi
)
echo "$out/$name.tar.gz"
