"""Builds a Python package's sdist and wheel from its pyproject.toml, with its own build backend."""

def _python_dist_impl(ctx):
    out = ctx.actions.declare_directory(ctx.label.name)
    inputs = ctx.files.srcs + [ctx.file.pyproject]
    args = ctx.actions.args()
    args.add(ctx.file.pyproject.dirname)
    args.add(out.path)
    args.add_all(inputs)
    ctx.actions.run(
        executable = ctx.executable._builder,
        arguments = [args],
        inputs = inputs,
        outputs = [out],
        mnemonic = "PythonDist",
        progress_message = "Building the sdist and wheel of %{label}",
    )
    return [DefaultInfo(files = depset([out]))]

python_dist = rule(
    implementation = _python_dist_impl,
    doc = "A directory holding the package's sdist and wheel, as `uv build` would write them.",
    attrs = {
        "pyproject": attr.label(allow_single_file = True, mandatory = True),
        "srcs": attr.label_list(allow_files = True, doc = "Every other file of the package, and the .gitignore above it."),
        "_builder": attr.label(default = "//python:build_dist", executable = True, cfg = "exec"),
    },
)
