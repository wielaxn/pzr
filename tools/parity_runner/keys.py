"""A harness's cache key and the reasons it changed.

The key hashes five groups of files and facts:
    harness   every file in tools/parity/<name>/
    inputs    the files its declared inputs name
    crates    the tree's build files (the root ones for the old tree, crates1/'s for the new), plus every file of the crates it
              declares and their workspace dependencies (for the new tree also the shared crates it names by path)
    pinned    the pinned game build (research-lock.json: build id, jar hash, version)
    golden    the id of the golden run it compares
A recorded pass stands until the key changes.
"""
import hashlib
import json
from dataclasses import dataclass

from .hashing import digest_map, expand_input, files_under

KEY_VERSION = 1
GROUPS = ("harness", "inputs", "crates", "pinned", "golden")
MAX_REASON_FILES = 3


@dataclass(frozen=True)
class Key:
    value: str
    parts: dict          # group -> {label: digest}


def rust_inputs(repo, graph, crate_names):
    """Files of the crates and of the workspace build setup that a Rust probe's result depends on."""
    files = [repo.root / f for f in repo.tree.build_files if (repo.root / f).is_file()]
    for name in sorted(graph.closure(crate_names)):
        files.extend(graph.source_files(name))
    return files


def input_files(repo, harness):
    found = set()
    for spec in harness.inputs:
        found.update(expand_input(repo.root, spec))
    return sorted(found)


def compute_key(repo, harness, graph, pinned, golden_run):
    """Key for the current files. `graph` may be None for a harness that declares no crates."""
    crate_files = rust_inputs(repo, graph, harness.crates) if harness.crates else []
    parts = {
        "harness": digest_map(repo.root, files_under(harness.folder)),
        "inputs": digest_map(repo.root, input_files(repo, harness)),
        "crates": digest_map(repo.root, crate_files),
        "pinned": pinned.as_parts(),
        "golden": {"run": golden_run.run_id} if golden_run else {},
    }
    return Key(_hash(parts), parts)


def _hash(parts):
    text = json.dumps({"version": KEY_VERSION, "parts": parts}, sort_keys=True)
    return hashlib.sha256(text.encode()).hexdigest()


def explain_change(old_parts, new_parts):
    """Short reasons the key differs, one per changed group, naming up to a few files."""
    reasons = []
    for group in GROUPS:
        old, new = old_parts.get(group, {}), new_parts.get(group, {})
        changed = sorted(label for label in set(old) | set(new) if old.get(label) != new.get(label))
        if changed:
            reasons.append(_describe(group, changed, old, new))
    return reasons


def _describe(group, changed, old, new):
    shown = ", ".join(_label(group, c, old, new) for c in changed[:MAX_REASON_FILES])
    more = len(changed) - MAX_REASON_FILES
    return f"{group} changed: {shown}" + (f" (+{more} more)" if more > 0 else "")


def _label(group, label, old, new):
    if group in ("pinned", "golden"):
        return f"{label} {old.get(label, '-')} -> {new.get(label, '-')}"
    if label not in old:
        return f"{label} (added)"
    return f"{label} (removed)" if label not in new else label
