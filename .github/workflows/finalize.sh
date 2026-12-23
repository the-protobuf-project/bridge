#!/usr/bin/env bash
# Run by release.yaml (job finalize) when the draft release of a tag has
# everything: checks that its files are all there, then publishes it.
#
# The draft holds the source archive of the Bazel module and the binaries of
# the plugin (.github/workflows/binaries.yaml). A public repository's draft
# also holds the archive's provenance; a private one has none.
#
# Needs GH_TOKEN and GITHUB_REPOSITORY.
#
# Usage: .github/workflows/finalize.sh v0.2.0 true|false
#        (the tag, and whether the repository is private)

set -euo pipefail

TAG="$1"
PRIVATE="$2"
VERSION="${TAG#v}"

want=("tpp_bridge-$VERSION.tar.gz")
if [ "$PRIVATE" != true ]; then
  want+=("tpp_bridge-$VERSION.tar.gz.intoto.jsonl")
fi
for os in linux macos; do
  for arch in x86_64 aarch64; do
    want+=("protoc-gen-bridge-$VERSION-$os-$arch.tar.gz" "protoc-gen-bridge-$VERSION-$os-$arch.tar.gz.sha256")
  done
done

have="$(gh release view "$TAG" --repo "$GITHUB_REPOSITORY" --json assets --jq '.assets[].name')"
for name in "${want[@]}"; do
  grep -qxF "$name" <<<"$have" || { echo "::error::the draft release has no $name"; exit 1; }
done

latest=true
if [[ "$VERSION" == *-* ]]; then latest=false; fi
gh release edit "$TAG" --repo "$GITHUB_REPOSITORY" --draft=false --latest="$latest"
