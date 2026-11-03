"""File digests and the expansion of declared input paths."""
import glob
import hashlib
import os
from pathlib import Path

SKIPPED_DIRS = frozenset({"__pycache__", "target", ".git"})
CHUNK_BYTES = 1 << 20


def digest_file(path):
    """SHA-256 of a file's bytes (hex)."""
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(CHUNK_BYTES), b""):
            digest.update(chunk)
    return digest.hexdigest()


def files_under(folder):
    """Every file below `folder` except bytecode caches and build output."""
    found = []
    for current, dirs, files in os.walk(folder):
        dirs[:] = sorted(d for d in dirs if d not in SKIPPED_DIRS)
        found.extend(Path(current) / f for f in files if not f.endswith(".pyc"))
    return sorted(found)


def expand_input(root, spec):
    """Files named by a declared input: a file, a folder (recursively) or a glob. Empty when nothing matches."""
    root = Path(root)
    if any(ch in spec for ch in "*?["):
        matches = sorted(Path(m) for m in glob.glob(str(root / spec), recursive=True))
        return sorted({f for m in matches for f in (files_under(m) if m.is_dir() else [m])})
    target = root / spec
    if target.is_dir():
        return files_under(target)
    return [target] if target.is_file() else []


def digest_map(root, paths):
    """{repository-relative POSIX path: digest} for the given files."""
    root = Path(root).resolve()
    return {Path(p).resolve().relative_to(root).as_posix(): digest_file(p) for p in paths}
