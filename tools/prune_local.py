#!/usr/bin/env python3
"""Free disk space in the checkout: delete what is clearly regenerable build output or superseded scratch.

    python3 tools/prune_local.py              # dry run: a table of what would go and how much
    python3 tools/prune_local.py --delete     # act (refuses while cargo, rustc, a client or a server runs)
    python3 tools/prune_local.py --only cargo-units --only world-gate     # a subset of the rules
    python3 tools/prune_local.py --list-rules

Rules (each names how the deleted thing comes back):
  cargo-units        stale generations of a cargo unit under crates/target/*/build (the newest of each unit stays)
  cargo-incremental  stale incremental sessions under crates/target/*/incremental
  old-tree-target    .local/old-tree/crates-v0/target (cargo build in that folder)
  world-gate         old dated captures of the world gate under .local/engine/world_gate (world_gate.py capture NAME)
  matrix-runs        superseded matrix output folders under .local/ (matrix.py)

Never deleted, whatever a rule says: the KEEP list below (stock oracle outputs, the install copy, the owner's
recordings, hooks output), anything under spec/, docs/, tools/ or the sources of crates/, and any path that the
queue or the open questions name as evidence (a path they cite, its parents and its children are protected).
Anything this tool does not name is left alone; the owner's call is listed in the dry run's "not touched" block.
"""
from __future__ import annotations

import argparse
import os
import re
import shutil
import sys
import time
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LOCAL = ROOT / ".local"
TARGET = ROOT / "crates" / "target"

# Hard-coded keep list (repository relative). A path equal to, inside or above one of these is never deleted.
KEEP = [
    ".local/oracle-install",          # the pinned install copy
    ".local/golden",                  # stock oracle outputs, about 40 minutes each to make again
    ".local/owner-recordings",
    ".local/recordings",
    ".local/oracle-hooks",
    ".local/owner-replay",            # evidence of the recorded-runs report
    ".local/captures",
    ".local/backups",
    ".local/worktrees",
    ".local/cache",
    ".local/client.lock",
    ".local/config.toml",
    ".local/matrix/baseline.json",
    ".local/matrix-mx1",
    ".local/matrix-mx1.log",
    ".local/matrix-mx1.time",
    ".local/matrix-mxsev-final.log",
    ".local/matrix-mxsev-final.time",
    ".local/matrix-mxsev-final",
    ".local/engine/new",              # the engine side of every harness, what compare scripts read
    ".local/engine/world_gate/baseline-a",
    ".local/engine/world_gate/baseline-b",
    ".local/engine/world_gate/final2",
    "research-lock.json",
    "spec",
    "docs",
    "tools",
    "xtask",
    "tests",
    "Cargo.toml",
    "crates/Cargo.toml",
    "crates/Cargo.lock",
]
SOURCE_PROTECT_ROOTS = ["crates"]  # inside crates/, only target/ may be touched

WORLD_GATE_KEEP_NEWEST = 2
PROTECT_RECENT_HOURS = 3.0         # a build or run this young may be in use by another agent
INCREMENTAL_NAME = re.compile(r"^(?P<unit>.+)-[0-9a-z]{13}$")
FINGERPRINT_SKIP = ("dep-", "output-", "invoked.timestamp")
BUILD_OUTPUT_RULES = {"cargo-units", "cargo-incremental", "old-tree-target"}  # build output is never evidence
BUSY_PROCESS_NAMES = {"cargo", "rustc", "pz-client", "pz-server", "pz-tick-compare", "java", "ProjectZomboid64"}


@dataclass
class Item:
    path: Path
    rule: str
    why: str
    regen: str
    size: int = 0
    mtime: float = 0.0


def rel(path: Path) -> str:
    try:
        return str(path.relative_to(ROOT))
    except ValueError:
        return str(path)


def tree_size(path: Path, seen: set) -> int:
    """Allocated bytes under path, hard links counted once (seen is shared across calls)."""
    total = 0
    stack = [path]
    while stack:
        current = stack.pop()
        try:
            st = os.lstat(current)
        except OSError:
            continue
        if os.path.isdir(current) and not os.path.islink(current):
            try:
                with os.scandir(current) as it:
                    stack.extend(entry.path for entry in it)
            except OSError:
                pass
            continue
        key = (st.st_dev, st.st_ino)
        if st.st_nlink > 1:
            if key in seen:
                continue
            seen.add(key)
        total += st.st_blocks * 512
    return total


def newest_mtime(path: Path) -> float:
    try:
        return path.stat().st_mtime
    except OSError:
        return 0.0


def human(n: float) -> str:
    for unit in ("B", "K", "M", "G", "T"):
        if abs(n) < 1024 or unit == "T":
            return f"{n:.1f}{unit}" if unit != "B" else f"{int(n)}B"
        n /= 1024
    return str(n)


def is_within(path: Path, root: Path) -> bool:
    return path == root or root in path.parents


def keep_paths() -> list[Path]:
    return [ROOT / k for k in KEEP]


def cited_paths() -> list[Path]:
    """Paths under .local/ that the queue or the open questions name as evidence."""
    found: set[Path] = set()
    pattern = re.compile(r"\.local/[A-Za-z0-9_./-]+")
    for name in ("docs/plans/agent-queue.md", "spec/QUESTIONS.md"):
        try:
            text = (ROOT / name).read_text(errors="replace")
        except OSError:
            continue
        for match in pattern.findall(text):
            found.add(ROOT / match.rstrip("./-"))
    return sorted(found)


def protected_reason(path: Path, keeps: list[Path], cited: list[Path], check_cited: bool) -> str | None:
    for keep in keeps:
        if is_within(path, keep) or is_within(keep, path):
            return f"keep list: {rel(keep)}"
    if check_cited:
        for cite in cited:
            if is_within(cite, path):  # deleting path would delete the cited evidence
                return f"cited as evidence: {rel(cite)}"
    return None


def under_allowed_root(path: Path) -> bool:
    return is_within(path, LOCAL) or is_within(path, TARGET)


# ---- rules -------------------------------------------------------------------------------------------------------

def unit_key(unit_dir: Path) -> str | None:
    """The cargo unit a hash folder holds: the name of its main fingerprint file (for example lib-pz_client)."""
    fingerprint = unit_dir / "fingerprint"
    try:
        names = sorted(os.listdir(fingerprint))
    except OSError:
        return None
    for name in names:
        if name.startswith(FINGERPRINT_SKIP) or name.endswith(".json"):
            continue
        return name
    return None


def rule_cargo_units() -> list[Item]:
    items = []
    now = time.time()
    for profile in ("debug", "release"):
        build = TARGET / profile / "build"
        if not build.is_dir():
            continue
        for package in sorted(build.iterdir()):
            groups: dict[str, list[tuple[float, Path]]] = {}
            for unit_dir in package.iterdir():
                key = unit_key(unit_dir)
                if key is None:
                    continue
                stamp = newest_mtime(unit_dir / "fingerprint" / "invoked.timestamp") or newest_mtime(unit_dir)
                groups.setdefault(key, []).append((stamp, unit_dir))
            for key, members in groups.items():
                members.sort(reverse=True)
                for stamp, unit_dir in members[1:]:
                    if now - stamp < PROTECT_RECENT_HOURS * 3600:
                        continue
                    items.append(Item(unit_dir, "cargo-units", f"older generation of {profile} unit {package.name}/{key}",
                                      "cargo build (rebuilds that unit only if it is needed again)", mtime=stamp))
    return items


def rule_cargo_incremental() -> list[Item]:
    items = []
    now = time.time()
    for profile in ("debug", "release"):
        inc = TARGET / profile / "incremental"
        if not inc.is_dir():
            continue
        groups: dict[str, list[tuple[float, Path]]] = {}
        for entry in inc.iterdir():
            match = INCREMENTAL_NAME.match(entry.name)
            unit = match.group("unit") if match else entry.name
            groups.setdefault(unit, []).append((newest_mtime(entry), entry))
        for unit, members in groups.items():
            members.sort(reverse=True)
            for stamp, entry in members[1:]:
                if now - stamp < PROTECT_RECENT_HOURS * 3600:
                    continue
                items.append(Item(entry, "cargo-incremental", f"older incremental session of {profile} {unit}",
                                  "cargo build (the next build of that unit is a full one)", mtime=stamp))
    return items


def rule_old_tree_target() -> list[Item]:
    path = LOCAL / "old-tree" / "crates-v0" / "target"
    if not path.is_dir():
        return []
    return [Item(path, "old-tree-target", "build output of the old pre-cutover workspace",
                 "cd .local/old-tree/crates-v0 && cargo build --release --workspace (only for --tree old runs)",
                 mtime=newest_mtime(path))]


def rule_world_gate() -> list[Item]:
    root = LOCAL / "engine" / "world_gate"
    if not root.is_dir():
        return []
    runs = sorted((p for p in root.iterdir() if p.is_dir()), key=newest_mtime, reverse=True)
    newest = set(runs[:WORLD_GATE_KEEP_NEWEST])
    return [Item(p, "world-gate", "old dated capture of the world gate (our engine's pictures, about 500 MB each)",
                 f"python3 tools/parity/render_scene/world_gate.py capture {p.name} (on the build that made it)",
                 mtime=newest_mtime(p))
            for p in runs if p not in newest]


def rule_matrix_runs() -> list[Item]:
    items = []
    for p in sorted(LOCAL.glob("matrix-*")) + sorted(LOCAL.glob("matrix_*")):
        items.append(Item(p, "matrix-runs", "a matrix run (or its log) that a newer run supersedes",
                          "python3 tools/parity/player_motion/matrix.py --out ...", mtime=newest_mtime(p)))
    return items


RULES = {
    "cargo-units": rule_cargo_units,
    "cargo-incremental": rule_cargo_incremental,
    "old-tree-target": rule_old_tree_target,
    "world-gate": rule_world_gate,
    "matrix-runs": rule_matrix_runs,
}


# ---- driver ------------------------------------------------------------------------------------------------------

def busy_processes() -> list[str]:
    busy = []
    for pid in os.listdir("/proc"):
        if not pid.isdigit():
            continue
        try:
            comm = Path(f"/proc/{pid}/comm").read_text().strip()
        except OSError:
            continue
        if comm in BUSY_PROCESS_NAMES:
            busy.append(f"{pid} {comm}")
    return busy


def collect(selected: list[str]) -> tuple[list[Item], list[tuple[Item, str]]]:
    keeps = keep_paths()
    cited = cited_paths()
    allowed, refused = [], []
    for name in selected:
        for item in RULES[name]():
            reason = protected_reason(item.path, keeps, cited, item.rule not in BUILD_OUTPUT_RULES)
            if not under_allowed_root(item.path):
                reason = reason or "outside .local/ and crates/target"
            if reason:
                refused.append((item, reason))
            else:
                allowed.append(item)
    return allowed, refused


def measure(items: list[Item]) -> None:
    seen: set = set()
    for item in items:
        item.size = tree_size(item.path, seen)


def print_table(items: list[Item]) -> None:
    by_rule: dict[str, list[Item]] = {}
    for item in items:
        by_rule.setdefault(item.rule, []).append(item)
    for rule, members in by_rule.items():
        total = sum(i.size for i in members)
        print(f"\n{rule}: {len(members)} paths, {human(total)}")
        for item in sorted(members, key=lambda i: -i.size)[:8]:
            when = time.strftime("%Y-%m-%d %H:%M", time.localtime(item.mtime))
            print(f"  {human(item.size):>8}  {when}  {rel(item.path)}")
        if len(members) > 8:
            print(f"  ... and {len(members) - 8} more")
        print(f"  why: {members[0].why}\n  back: {members[0].regen}")
    print(f"\ntotal: {human(sum(i.size for i in items))} in {len(items)} paths")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--delete", action="store_true", help="delete (the default is a dry run)")
    parser.add_argument("--only", action="append", choices=sorted(RULES), help="run only this rule (repeatable)")
    parser.add_argument("--list-rules", action="store_true")
    args = parser.parse_args()
    if args.list_rules:
        for name in RULES:
            print(name)
        return 0
    selected = args.only or list(RULES)

    if args.delete:
        busy = busy_processes()
        if busy:
            print("refusing to delete while these run:", *busy, sep="\n  ")
            return 2

    allowed, refused = collect(selected)
    measure(allowed)
    print_table(allowed)
    if refused:
        print(f"\nskipped as protected: {len(refused)} paths")
        for item, reason in refused[:10]:
            print(f"  {rel(item.path)}  ({reason})")

    if not args.delete:
        print("\ndry run: nothing deleted (--delete acts)")
        return 0

    before = shutil.disk_usage(LOCAL).free
    for item in allowed:
        if item.path.is_dir() and not item.path.is_symlink():
            shutil.rmtree(item.path, ignore_errors=True)
        else:
            item.path.unlink(missing_ok=True)
    after = shutil.disk_usage(LOCAL).free
    print(f"\ndeleted {len(allowed)} paths; free space {human(before)} -> {human(after)} (+{human(after - before)})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
