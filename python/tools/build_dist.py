"""Builds one package's sdist, and its wheel from that sdist, as ``uv build`` does.

python build_dist.py <package directory> <output directory> <file>...
"""

from __future__ import annotations

import os
import shutil
import sys
import tarfile
import tempfile
from pathlib import Path

from hatchling.build import build_sdist, build_wheel

if __name__ == "__main__":
    package, out = Path(sys.argv[1]), Path(sys.argv[2]).absolute()
    with tempfile.TemporaryDirectory() as scratch:
        # A copy of the named files alone, laid out as in the repository: hatchling packages
        # whatever else it finds beside them, and reads the .gitignore above the package.
        for file in sys.argv[3:]:
            copy = Path(scratch, "repository", file)
            copy.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(file, copy)
        os.chdir(Path(scratch, "repository", package))
        sdist = build_sdist(str(out))

        # From the sdist, not the repository: an sdist that lacks a file fails here.
        with tarfile.open(out / sdist) as archive:
            archive.extractall(Path(scratch, "sdist"), filter="data")
        os.chdir(Path(scratch, "sdist", sdist.removesuffix(".tar.gz")))
        build_wheel(str(out))
