"""Which harnesses to run: by name, by state, or by the files a change touches."""
from fnmatch import fnmatchcase
from pathlib import Path, PurePosixPath

PARITY_PREFIX = "tools/parity/"
RUNNER_PATHS = ("tools/parity.py", "tools/parity_runner/")
ORACLE_PATHS = ("tools/oracle/", "tools/oracle_mod/")
WORKSPACE_BUILD_FILES = ("Cargo.toml", "Cargo.lock", ".cargo/", "rust-toolchain.toml")
NEW_TREE_BUILD_FILES = ("crates1/Cargo.toml", "crates1/Cargo.lock", "crates1/.cargo/", ".cargo/", "rust-toolchain.toml")
PINNED_BUILD_FILE = "research-lock.json"


def _under(path, prefix):
    return path == prefix.rstrip("/") or (prefix.endswith("/") and path.startswith(prefix))


def _matches_input(path, spec):
    if any(ch in spec for ch in "*?["):
        return fnmatchcase(path, spec) or any(fnmatchcase(parent, spec) for parent in _parents(path))
    return path == spec or path.startswith(spec.rstrip("/") + "/")


def _parents(path):
    return [p.as_posix() for p in PurePosixPath(path).parents if p.as_posix() != "."]


def _reason_for_path(harness, path, graph):
    """Why `path` can change this harness's result, or None."""
    if _under(path, f"{PARITY_PREFIX}{harness.name}/"):
        return f"{path} is part of the harness"
    for spec in harness.inputs:
        if _matches_input(path, spec):
            return f"{path} is a declared input"
    if path == PINNED_BUILD_FILE:
        return "the pinned build changed"
    if any(_under(path, p) for p in RUNNER_PATHS):
        return "the runner changed"
    if harness.needs_oracle and any(_under(path, p) for p in ORACLE_PATHS):
        return f"{path} is part of the oracle"
    return _reason_for_crates(harness, path, graph)


def _build_files(graph):
    return NEW_TREE_BUILD_FILES if getattr(graph, "workspace", ".") != "." else WORKSPACE_BUILD_FILES


def _reason_for_crates(harness, path, graph):
    if not harness.crates or graph is None:
        return None
    if any(_under(path, p) for p in _build_files(graph)):
        return f"{path} is a workspace build file"
    package = graph.package_of(path)
    if package and package in graph.closure(harness.crates):
        if package in harness.crates:
            return f"crate {package} (declared) changed"
        return f"crate {package} (a dependency of {', '.join(harness.crates)}) changed"
    return None


def affected_by(harnesses, changed_paths, graph):
    """{harness name: first reason} for the harnesses the changed repository-relative paths can affect."""
    result = {}
    for name, harness in sorted(harnesses.items()):
        for path in changed_paths:
            reason = _reason_for_path(harness, _normalise(path), graph)
            if reason:
                result[name] = reason
                break
    return result


def _normalise(path):
    path = path.strip()
    while path.startswith("./"):
        path = path[2:]
    return path


def read_changed_files(path):
    """One repository-relative path per line; blank lines and # comments are ignored."""
    lines = [line.strip() for line in Path(path).read_text().splitlines()]
    return [line for line in lines if line and not line.startswith("#")]
