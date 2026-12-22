#!/bin/sh
# Copyright 2026 The Protobuf Project authors.
# SPDX-License-Identifier: Apache-2.0
#
# Stamps a release version into the Bazel module tpp_bridge and into
# protoc-gen-bridge, before the release is tagged. The Bazel Central Registry
# takes the version from MODULE.bazel at the tag, and the plugin writes its
# own into the header of every file it generates.
#
#   scripts/set-version.sh 0.2.0           stamp it
#   scripts/set-version.sh --check 0.2.0   fail unless it is stamped
#
# A release is then:
#
#   scripts/set-version.sh 0.2.0
#   just update && ./examples/petstore/generate.sh && just check
#   git commit -am "release: v0.2.0"
#   git tag v0.2.0 && git push origin HEAD v0.2.0
#
# The version in Cargo.toml stays as it is: the crate is not published, and
# crate_universe's lockfile would change with it.
set -eu
cd "$(dirname "$0")/.."
check=0
if [ "${1:-}" = "--check" ]; then
  check=1
  shift
fi
version=$(printf '%s' "${1:-}" | sed 's/^v//')
if ! printf '%s' "$version" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$'; then
  echo "usage: scripts/set-version.sh [--check] X.Y.Z[-prerelease]" >&2
  exit 2
fi
module="    version = \"$version\","
plugin="const VERSION: &str = \"v$version\";"
if [ "$check" = 1 ]; then
  bad=0
  grep -qxF "$module" MODULE.bazel || { echo "MODULE.bazel does not name $version" >&2; bad=1; }
  grep -qxF "$plugin" protoc-gen-bridge/src/main.rs || { echo "main.rs does not name v$version" >&2; bad=1; }
  exit "$bad"
fi
sed -i.bak "s|^    version = \"[^\"]*\",\$|$module|" MODULE.bazel
# An "&" in a sed replacement is the matched text, so the pattern keeps it.
sed -i.bak "s|^\(const VERSION: &str = \)\"[^\"]*\";\$|\1\"v$version\";|" protoc-gen-bridge/src/main.rs
rm -f MODULE.bazel.bak protoc-gen-bridge/src/main.rs.bak
"$0" --check "$version"
echo "stamped $version; now update the golden files and the example (see above)"
