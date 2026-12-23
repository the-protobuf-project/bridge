#!/usr/bin/env bash
# Run by bazel-contrib's release_ruleset workflow (release.yaml) at the
# release tag, from the repository root, after the Bazel tests pass.
#
# Writes the source archive of the Bazel module tpp_bridge,
# tpp_bridge-<version>.tar.gz, which that workflow attests and attaches to
# the release, and prints the release notes on stdout.
#
# With PRIVATE=true the notes are those of a private repository: no BCR and
# no provenance.
#
# Usage: .github/workflows/release_prep.sh v0.2.0

set -euo pipefail

TAG="$1"
VERSION="${TAG#v}"
REPO="${GITHUB_REPOSITORY:-the-protobuf-project/bridge}"
PREFIX="tpp_bridge-$VERSION"
ARCHIVE="$PREFIX.tar.gz"

# The BCR rejects an archive whose MODULE.bazel names another version.
scripts/set-version.sh --check "$VERSION" >&2

# What the module needs, as it is at the tag, and nothing else: the plugin
# with its lockfiles, the rule that runs it (bazel/), and e2e. Not the
# examples or the docs. git archive leaves out what is not committed.
git archive --format=tar --prefix="$PREFIX/" HEAD -- \
  MODULE.bazel BUILD.bazel .bazelignore .bazelrc .bazelversion LICENSE \
  bazel protoc-gen-bridge e2e \
  | gzip -n > "$ARCHIVE"
if command -v sha256sum > /dev/null; then
  sha256sum "$ARCHIVE" > "$ARCHIVE.sha256"
else
  shasum -a 256 "$ARCHIVE" > "$ARCHIVE.sha256"
fi

INTRO="\`protoc-gen-bridge\` is a kiln plugin that writes the converters and adapters
between a gRPC service and the SDK of the REST API it answers from, in Go and
Rust. It reads kiln's API graph; under protoc and buf it runs kiln, so kiln
must be installed or \`KILN\` must name it."

BINARIES="### Binaries

The plugin, built with \`cargo --locked\` from the tag, for linux and macos on
x86_64 and aarch64: \`protoc-gen-bridge-$VERSION-<os>-<arch>.tar.gz\`, each with
a \`.sha256\`. Unpack it and put \`protoc-gen-bridge\` on \`PATH\`, where kiln finds it."

if [ "${PRIVATE:-false}" = true ]; then
  cat <<EOF
## bridge $TAG

$INTRO

The repository is private, so this release is not on the Bazel Central
Registry and its archive carries no build provenance.

### Bazel

With access to this repository:

\`\`\`starlark
bazel_dep(name = "tpp_bridge", version = "$VERSION")
git_override(
    module_name = "tpp_bridge",
    remote = "https://github.com/$REPO.git",
    tag = "$TAG",
)
\`\`\`

\`@tpp_bridge//protoc-gen-bridge\` is the plugin.

### Cargo

\`\`\`sh
cargo install --git https://github.com/$REPO --tag $TAG protoc-gen-bridge
\`\`\`

$BINARIES
EOF
  exit 0
fi

cat <<EOF
## bridge $TAG

$INTRO

### Bazel

\`tpp_bridge\` on the Bazel Central Registry:

\`\`\`starlark
bazel_dep(name = "tpp_bridge", version = "$VERSION")
\`\`\`

\`@tpp_bridge//protoc-gen-bridge\` is the plugin.

### Cargo

\`\`\`sh
cargo install --git https://github.com/$REPO --tag $TAG protoc-gen-bridge
\`\`\`

$BINARIES

The archive carries SLSA build provenance (\`$ARCHIVE.intoto.jsonl\`):

\`\`\`sh
gh attestation verify $ARCHIVE --repo $REPO --signer-repo bazel-contrib/.github
\`\`\`
EOF
