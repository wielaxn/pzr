"""`--tree both`: after a harness ran on the old and the new tree, are the files its probes wrote equal?

A harness declares them as `outputs` (files, folders or globs under the engine output folder, `{engine_out}`). Each tree writes
them under its own folder (.local/engine and .local/engine/new); the same relative path in both must hold the same bytes.
An accepted difference needs a line in the roadmap with the reason (docs/design/ecs.md 12.5).
"""
from dataclasses import dataclass, field

from .hashing import digest_file, expand_input
from .tree import NEW, OLD, engine_out_dir

MAX_LISTED = 5
MAX_LINE_CHARS = 160


@dataclass
class TreeComparison:
    name: str
    files: int = 0                                   # files found in the old tree's outputs
    differences: list = field(default_factory=list)  # one text per differing, missing or extra file
    declared: bool = True                            # the harness names outputs at all

    @property
    def equal(self):
        return self.declared and not self.differences


def output_files(root, tree, harness):
    """{path relative to the tree's engine output folder: file} for the harness's declared outputs."""
    base = engine_out_dir(root, tree)
    found = {}
    for spec in harness.outputs:
        for path in expand_input(base, spec):
            found[path.relative_to(base).as_posix()] = path
    return found


def first_difference(old_path, new_path):
    """`line N: old 'x' / new 'y'` for the first differing line of two text files, or a note for binary or differing sizes."""
    try:
        old_lines = old_path.read_text(errors="strict").splitlines()
        new_lines = new_path.read_text(errors="strict").splitlines()
    except (UnicodeDecodeError, OSError):
        return f"binary files differ ({old_path.stat().st_size} and {new_path.stat().st_size} bytes)"
    for number, (a, b) in enumerate(zip(old_lines, new_lines), 1):
        if a != b:
            return f"line {number}: old {a[:MAX_LINE_CHARS]!r} / new {b[:MAX_LINE_CHARS]!r}"
    return f"one file is shorter ({len(old_lines)} and {len(new_lines)} lines)"


def compare_outputs(root, harness):
    """Compares the two trees' output files of one harness."""
    result = TreeComparison(harness.name, declared=bool(harness.outputs))
    if not harness.outputs:
        return result
    old, new = output_files(root, OLD, harness), output_files(root, NEW, harness)
    result.files = len(old)
    for relative in sorted(set(old) | set(new)):
        if relative not in new:
            result.differences.append(f"{relative}: only the old tree wrote it")
        elif relative not in old:
            result.differences.append(f"{relative}: only the new tree wrote it")
        elif digest_file(old[relative]) != digest_file(new[relative]):
            result.differences.append(f"{relative}: {first_difference(old[relative], new[relative])}")
    return result


def describe(comparison):
    """One report line (plus a few indented ones) for a comparison."""
    if not comparison.declared:
        return f"NOCOMPARE {comparison.name}: no `outputs` declared, so the two trees' files cannot be compared"
    if comparison.equal:
        return f"SAME {comparison.name} ({comparison.files} files)"
    shown = comparison.differences[:MAX_LISTED]
    more = len(comparison.differences) - len(shown)
    lines = [f"DIFFERENT {comparison.name}: {len(comparison.differences)} of {max(comparison.files, 1)} files differ"]
    lines += [f"    {text}" for text in shown] + ([f"    ... and {more} more"] if more else [])
    return "\n".join(lines)
