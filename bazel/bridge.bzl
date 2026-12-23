"""bridge_gen: runs protoc-gen-bridge through kiln.

    load("@tpp_bridge//bazel:bridge.bzl", "bridge_gen")

    bridge_gen(
        name = "petstore_bridge",
        srcs = glob(["proto/**/*.proto"]),
        proto_root = "proto",
        config = "bridge.yaml",
        kiln = "@kiln//:kiln",
        lang = "rust",
        sdk = "petstore_sdk",
        spec = "openapi.json",
    )

The output is one directory, named after the target, with what the plugin
writes in it: the same files as kiln --emit=bridge=DIR. Its file names come
from the protos, so Bazel cannot list them; a rule that takes the directory
(a copy, a filegroup, a genrule) sees all of them.

kiln is not in the Bazel Central Registry, so the caller says which kiln to
run: a file, such as a pinned release binary.
"""

def _join(*parts):
    return "/".join([p for p in parts if p and p != "."])

def _param(name, value):
    return ["-C", "bridge.{}={}".format(name, value)]

def _bridge_gen_impl(ctx):
    out = ctx.actions.declare_directory(ctx.label.name)
    root = _join(ctx.label.package, ctx.attr.proto_root)
    roots = [root] + [_join(ctx.label.package, r) for r in ctx.attr.import_roots]

    args = ctx.actions.args()
    args.add(ctx.file.kiln)
    args.add(ctx.executable.plugin)
    args.add("--emit=bridge=" + out.path)
    args.add_all(roots, before_each = "-I")
    for name, value in [
        ("lang", ctx.attr.lang),
        ("sdk", ctx.attr.sdk),
        ("service", ctx.attr.service),
        ("rust_proto", ctx.attr.rust_proto),
        ("module", ctx.attr.module),
        ("paths", ctx.attr.paths),
    ]:
        if value:
            args.add_all(_param(name, value))
    args.add_all(_param("spec", ctx.file.spec.path))
    if ctx.file.config:
        args.add_all(_param("config", ctx.file.config.path))
    for name, value in sorted(ctx.attr.params.items()):
        args.add_all(_param(name, value))
    args.add_all(ctx.files.srcs)

    ctx.actions.run_shell(
        outputs = [out],
        inputs = ctx.files.srcs + ctx.files.imports + [ctx.file.spec] +
                 ([ctx.file.config] if ctx.file.config else []),
        tools = [ctx.file.kiln, ctx.executable.plugin],
        arguments = [args],
        # kiln finds protoc-gen-bridge on PATH: put it in a directory of its
        # own, by its absolute path, since kiln runs the plugin from here.
        command = """set -eu
kiln="$PWD/$1"
plugin="$PWD/$2"
shift 2
bin="$(mktemp -d)"
trap 'rm -rf "$bin"' EXIT
ln -s "$plugin" "$bin/protoc-gen-bridge"
PATH="$bin:$PATH" "$kiln" "$@"
""",
        mnemonic = "BridgeGen",
        progress_message = "Generating the bridge of %{label}",
        use_default_shell_env = False,
    )
    return [DefaultInfo(files = depset([out]))]

bridge_gen = rule(
    implementation = _bridge_gen_impl,
    doc = "Runs protoc-gen-bridge on the protos, through kiln.",
    attrs = {
        "srcs": attr.label_list(
            allow_files = [".proto"],
            mandatory = True,
            doc = "The protos to generate for. Source files, not generated ones.",
        ),
        "proto_root": attr.string(
            doc = "The directory, below this package, that the import paths of srcs start at (as kiln -I). Empty is the package itself.",
        ),
        "imports": attr.label_list(
            allow_files = [".proto"],
            doc = "Protos that srcs import and that are not generated.",
        ),
        "import_roots": attr.string_list(
            doc = "The directories, below this package, that the imports are found in.",
        ),
        "lang": attr.string(
            mandatory = True,
            values = ["go", "rust"],
            doc = "The parameter lang: the language of the output.",
        ),
        "spec": attr.label(
            allow_single_file = True,
            mandatory = True,
            doc = "The parameter spec: the OpenAPI document of the source API.",
        ),
        "sdk": attr.string(
            mandatory = True,
            doc = "The parameter sdk: the SDK of the source API, a Go import path or a Rust crate.",
        ),
        "config": attr.label(
            allow_single_file = True,
            doc = "The parameter config: bridge.yaml, what the protos cannot say about the source API.",
        ),
        "service": attr.string(
            doc = "The parameter service: the Go module of protoc-gen-service's output; adds Handlers().",
        ),
        "rust_proto": attr.string(
            doc = "The parameter rust_proto: the Rust module where prost's packages are mounted.",
        ),
        "module": attr.string(
            doc = "The parameter module, for Go: as protoc-gen-go.",
        ),
        "paths": attr.string(
            doc = "The parameter paths, for Go: as protoc-gen-go.",
        ),
        "params": attr.string_dict(
            doc = "Any other parameter of the plugin, by name. An unknown one is the plugin's error.",
        ),
        "kiln": attr.label(
            allow_single_file = True,
            cfg = "exec",
            mandatory = True,
            doc = "The kiln binary to run: a file, or a target that makes one.",
        ),
        "plugin": attr.label(
            default = Label("//protoc-gen-bridge"),
            executable = True,
            cfg = "exec",
            doc = "The plugin. The one of this module, unless overridden.",
        ),
    },
)
