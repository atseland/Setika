"""Compile into a separate tree. Windows locks the input while ZipFile is open."""
import json
import sys
from pathlib import Path

# Private API pinned by BUILD_TOOL in fetch-pyodide.mjs.
from pyodide_build._py_compile import (
    _compile,
    _get_py_compiled_archive_name,
    _update_lockfile,
)

source, target = map(Path, sys.argv[1:])
if source.samefile(target):
    raise ValueError("Expected a separate output directory")
names = {}
for archive in sorted(source.iterdir()):
    if archive.suffix not in {".whl", ".zip"}:
        continue
    name = _get_py_compiled_archive_name(archive)
    if name is None:
        continue
    _compile(archive, target / name, keep=True, verbose=False)
    if archive.name != name:
        (target / archive.name).unlink()
    names[archive.name] = name

path = target / "pyodide-lock.json"
lock = _update_lockfile(target, json.loads(path.read_bytes()), names)
path.write_text(json.dumps(lock), encoding="utf-8")
