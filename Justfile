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
# rust-service needs runtime-rs, a private repository, so CI leaves it out.
example:
    ./examples/petstore/generate.sh
    test -z "$(gofmt -l examples/petstore/go)"
    cd examples/petstore/go && go vet ./... && go test -count=1 ./...
    cd examples/petstore/rust && cargo fmt --check
    cd examples/petstore/rust && cargo clippy --all-targets -- -D warnings
    cd examples/petstore/rust && cargo test
    cd examples/petstore/rust-service && cargo fmt --check
    cd examples/petstore/rust-service && cargo clippy --all-targets -- -D warnings
    cd examples/petstore/rust-service && cargo test
    git diff --exit-code -- examples/petstore/go examples/petstore/rust examples/petstore/rust-service

# The whole of GitHub's REST API, as a large document: generate, then each
# language's lints and the shared cases against a local mock. It fetches the
# document once, needs onramp, and takes some minutes, so check leaves it
# out. What it generates is not in git; its files are checked for length here.
# Last, the differential test: casegen makes cases for every method that
# reads only and is generated in both languages, Go records what its bridge
# does for each, and Rust must do the same, but for the kinds of difference
# that examples/github/differences.txt lists.
github:
    ./examples/github/generate.sh
    test -z "$(gofmt -l examples/github/go/*.go examples/github/go/casegen)"
    test -z "$(find examples/github/go/gen -type f -name '*bridge*.go' | xargs gofmt -l)"
    cd examples/github/go && go vet ./... && go test -count=1 .
    cd examples/github/rust && cargo fmt --check
    cd examples/github/rust && cargo clippy -p github --all-targets -- -D warnings
    cd examples/github/rust && cargo test
    test -z "$(find examples/github/go/gen examples/github/rust/gen -type f -name '*bridge*' -not -name '*.md' | xargs wc -l | awk '$1 > 200 && $2 != "total"')"
    cd examples/github/go && go run ./casegen
    cd examples/github/go && CASES_ALL=../cases-all go test -count=1 -run '^TestRecord$' .
    cd examples/github/rust && cargo test --test differ -- --ignored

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
