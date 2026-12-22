# Common tasks. `just check` is what CI runs.

check: plugin example lines bazel

# The plugin: format, lints, unit tests, golden cases.
plugin:
    cd protoc-gen-bridge && cargo fmt --check
    cd protoc-gen-bridge && cargo clippy --all-targets -- -D warnings
    cd protoc-gen-bridge && cargo test
    cd protoc-gen-bridge && kiln plugin test

# Petstore: generate, then each language's format check, lints and the
# shared cases against a local mock. Nothing generated may have changed.
example:
    ./examples/petstore/generate.sh
    test -z "$(gofmt -l examples/petstore/go)"
    cd examples/petstore/go && go vet ./... && go test ./...
    cd examples/petstore/rust && cargo fmt --check
    cd examples/petstore/rust && cargo clippy --all-targets -- -D warnings
    cd examples/petstore/rust && cargo test
    git diff --exit-code -- examples/petstore/go examples/petstore/rust

# No file over 200 lines, and every diagram is what its source makes.
lines:
    ./scripts/check-lines.sh
    node docs/assets/kit/render.ts docs/assets --check

# The Bazel module tpp_bridge: the plugin and its tests, then e2e, a module
# that depends on it as a consumer would.
bazel:
    bazel build //...
    bazel test //...
    cd e2e && bazel build //...

# Redraw the diagrams from their .diagram.ts sources.
diagrams:
    node docs/assets/kit/render.ts docs/assets

# Rewrite the golden files after a change to the output.
update:
    cd protoc-gen-bridge && kiln plugin test --update
