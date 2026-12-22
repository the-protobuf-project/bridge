# Common tasks. `just check` is what CI runs.

check: plugin example lines

# The plugin: format, lints, unit tests, golden cases.
plugin:
    cd protoc-gen-bridge && cargo fmt --check
    cd protoc-gen-bridge && cargo clippy --all-targets -- -D warnings
    cd protoc-gen-bridge && cargo test
    cd protoc-gen-bridge && kiln plugin test

# Petstore: generate, then gofmt, vet and the cases against a local mock.
example:
    ./examples/petstore/generate.sh
    test -z "$(gofmt -l examples/petstore/go)"
    cd examples/petstore/go && go vet ./... && go test ./...
    git diff --exit-code -- examples/petstore/go

# No file over 200 lines.
lines:
    ./scripts/check-lines.sh

# Rewrite the golden files after a change to the output.
update:
    cd protoc-gen-bridge && kiln plugin test --update
