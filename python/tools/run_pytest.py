"""Runs pytest from ``python/`` with its ``pyproject.toml``, as ``uv run pytest`` does."""

from __future__ import annotations

import os
import sys
from pathlib import Path


def as_uv_run() -> None:
    """Gives child processes what ``uv run`` does: this interpreter as ``python3``, and its
    packages. The generators format their output with ``python -m ruff``, and the fake sandbox
    runs ``python3``."""
    interpreter = (os.path.realpath(sys.prefix), os.path.realpath(sys.base_prefix))
    packages = [
        path for path in sys.path if path and not os.path.realpath(path).startswith(interpreter)
    ]
    os.environ["PYTHONPATH"] = os.pathsep.join(packages)
    os.environ["PATH"] = os.pathsep.join([str(Path(sys.executable).parent), os.environ["PATH"]])


if __name__ == "__main__":
    import pytest

    os.chdir(Path(__file__).absolute().parents[1])
    as_uv_run()
    sys.exit(pytest.main(["-p", "no:cacheprovider", *sys.argv[1:]]))
