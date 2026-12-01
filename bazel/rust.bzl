"""Rust targets for a Cargo package: dependencies, lints and CARGO_PKG_* come from its Cargo.toml."""

load("@crates//:defs.bzl", "aliases", "all_crate_deps")
load("@rules_rust//cargo:defs.bzl", "cargo_toml_env_vars", "extract_cargo_lints")
load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_doc_test", "rust_library", "rust_test")

def cargo_package():
    """Declares what every target of the calling package shares. Call once per Cargo package."""
    native.exports_files(["Cargo.toml"], visibility = ["//visibility:public"])
    cargo_toml_env_vars(name = "cargo_env", src = "Cargo.toml", workspace = "//:Cargo.toml")
    extract_cargo_lints(name = "cargo_lints", manifest = "Cargo.toml", workspace = "//:Cargo.toml")

def _from_cargo(deps, dev):
    return dict(
        aliases = aliases(normal = True, proc_macro = True, normal_dev = dev, proc_macro_dev = dev),
        deps = deps + all_crate_deps(normal = True, normal_dev = dev),
        proc_macro_deps = all_crate_deps(proc_macro = True, proc_macro_dev = dev),
        lint_config = ":cargo_lints",
        rustc_env_files = [":cargo_env"],
    )

def cargo_library(name, deps = [], **kwargs):
    """A library crate, plus its unit tests and the doc tests in its README.

    Args:
        name: the crate name, with underscores.
        deps: crates of this workspace it depends on.
        **kwargs: passed to rust_library.
    """
    rust_library(name = name, **(_from_cargo(deps, dev = False) | kwargs))
    cargo_test(name = name + "_unit_test", crate = ":" + name)
    rust_doc_test(
        name = name + "_doc_test",
        crate = ":" + name,
        deps = deps + all_crate_deps(normal = True, normal_dev = True),
    )

def cargo_binary(name, deps = [], **kwargs):
    """A binary crate, plus its unit tests."""
    rust_binary(name = name, **(_from_cargo(deps, dev = False) | kwargs))
    cargo_test(name = name + "_unit_test", crate = ":" + name)

def cargo_test(name, deps = [], **kwargs):
    """A test crate, or with `crate` the unit tests of a library or binary; dev-dependencies included."""
    rust_test(name = name, **(_from_cargo(deps, dev = True) | kwargs))
