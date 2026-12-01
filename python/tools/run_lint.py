"""Runs ruff and mypy from ``python/`` with its ``pyproject.toml``, as CI did with ``uv run``."""

from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

from run_pytest import as_uv_run

# Named rather than ``.``: Bazel writes its own launcher scripts beside these.
SOURCES = ["api", "sandbox", "scripts", "tests", "tools"]
COMMANDS = [
    ["ruff", "check", "--no-cache", *SOURCES],
    ["ruff", "format", "--no-cache", "--check", *SOURCES],
    ["mypy", f"--cache-dir={os.devnull}"],
]

if __name__ == "__main__":
    os.chdir(Path(__file__).absolute().parents[1])
    as_uv_run()
    failed = [
        " ".join(command[:2])
        for command in COMMANDS
        if subprocess.run([sys.executable, "-m", *command], check=False).returncode
    ]
    sys.exit(f"failed: {', '.join(failed)}" if failed else 0)
