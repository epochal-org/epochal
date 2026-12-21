"""Checks a built package: one sdist and one wheel, named and versioned as its pyproject says,
and a wheel that imports with what its metadata declares.

python check_dist.py <pyproject.toml> <dist directory> [--wheel <dist directory>]...
    [--package <name>]...

``--wheel`` and ``--package`` name what the test supplies beside the wheel: other packages of
this repository as built, and third-party packages. Each must be declared by the wheel, or by a
supplied wheel it declares, so a dependency dropped from the metadata fails here.
"""

from __future__ import annotations

import argparse
import email
import importlib
import re
import sys
import tarfile
import tempfile
import zipfile
from email.message import Message
from pathlib import Path

import tomllib


def metadata(wheel: Path) -> Message:
    with zipfile.ZipFile(wheel) as archive:
        name = next(name for name in archive.namelist() if name.endswith(".dist-info/METADATA"))
        return email.message_from_bytes(archive.read(name))


def canonical(name: str) -> str:
    return re.sub(r"[-_.]+", "-", name).lower()


def requires(wheel: Path) -> set[str]:
    declared = metadata(wheel).get_all("Requires-Dist") or []
    return {canonical(re.split(r"[^\w.-]", line, maxsplit=1)[0]) for line in declared}


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("pyproject", type=Path)
    parser.add_argument("dist", type=Path)
    parser.add_argument("--wheel", type=Path, action="append", default=[])
    parser.add_argument("--package", action="append", default=[])
    args = parser.parse_args()

    project = tomllib.loads(args.pyproject.read_text())["project"]
    stem = f"{project['name'].replace('-', '_')}-{project['version']}"
    names = sorted(path.name for path in args.dist.iterdir())
    assert names == [f"{stem}-py3-none-any.whl", f"{stem}.tar.gz"], names
    wheel = args.dist / names[0]

    assert metadata(wheel)["Name"] == project["name"], metadata(wheel)["Name"]
    assert metadata(wheel)["Version"] == project["version"], metadata(wheel)["Version"]
    with zipfile.ZipFile(wheel) as archive:
        modules = [name for name in archive.namelist() if name.startswith("epochal/")]
    assert any(name.endswith("/py.typed") for name in modules), modules
    assert "epochal/__init__.py" not in modules, "epochal is a namespace package"

    with tarfile.open(args.dist / names[1]) as sdist:
        assert f"{stem}/pyproject.toml" in sdist.getnames(), sdist.getnames()

    declared = requires(wheel)
    supplied = [next(directory.glob("*.whl")) for directory in args.wheel]
    for dependency in supplied:
        name = canonical(metadata(dependency)["Name"])
        assert name in declared, f"{project['name']} does not declare {name}"
        declared |= requires(dependency)
    undeclared = {canonical(name) for name in args.package} - declared
    assert not undeclared, f"{project['name']} does not declare {undeclared}"

    with tempfile.TemporaryDirectory() as scratch:
        for index, file in enumerate((wheel, *supplied)):
            with zipfile.ZipFile(file) as archive:
                archive.extractall(Path(scratch, str(index)))
            sys.path.insert(0, str(Path(scratch, str(index))))
        origin = importlib.import_module(project["name"].replace("-", ".")).__file__
        assert origin is not None
        assert origin.startswith(str(Path(scratch, "0"))), origin
