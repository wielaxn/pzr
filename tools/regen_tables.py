#!/usr/bin/env python3
"""Regenerates the generated tables and test-case files that are not committed, and checks that they are still what the generators write.

    python3 tools/regen_tables.py                 write every ignored generated file (what a fresh clone runs once)
    python3 tools/regen_tables.py --missing       write only the groups that have a missing file (what the runners call)
    python3 tools/regen_tables.py --check         regenerate into a temporary tree and compare with the files on disk; exit 1 on a difference
    python3 tools/regen_tables.py --check --twice regenerate two times and also require the two runs to agree byte for byte
    python3 tools/regen_tables.py --list          the groups: generator, outputs, whether they are ignored or kept, what they read
    python3 tools/regen_tables.py --write-gitignore   rewrite the managed block of .gitignore from the groups below
    python3 tools/regen_tables.py --all           with the plain mode: also rewrite the groups that stay committed

A group is one generator script and the files it writes. Two kinds:
  ignored  the output is a pure function of the generator, repo files and (for some) a local golden dump; it is listed in
           .gitignore and a fresh clone makes it with this tool.
  kept     the output is committed, because the numbers come from a measured oracle run (statistical, or no generator can redo it
           without a game run) or because it is a spec deliverable. Its generator is listed so the file can be checked, but a plain run
           never overwrites it (use --all).
Generators read only the repository and `.local/golden/<dump>/2026*` (the newest run). Outputs were identical between two different dump
runs when this was written (2026-11-05), so a new dump run does not change them. Python 3.11+, standard library only.
"""
import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GITIGNORE = ".gitignore"
BLOCK_BEGIN = "# BEGIN generated tables (managed by tools/regen_tables.py --write-gitignore; make them with: python3 tools/regen_tables.py)"
BLOCK_END = "# END generated tables"
CASES = "tests/sim/cases"
# Files inside an ignored directory that are written by hand and stay committed.
HAND_WRITTEN = (f"{CASES}/items/_smoke.jsonl", f"{CASES}/navigation/_probe.jsonl")
# Repo files the generators read besides their own scripts (copied into the temporary tree by --check).
SUPPORT_FILES = ("tests/sim/combat_keys.txt", f"{CASES}/skills/trait_names.json", "tests/oracle/sim/model_paths.py")   # model_paths: gen_navigation.py picks tie routes with it
SUPPORT_GLOBS = ("tests/sim/*.py",)


@dataclass(frozen=True)
class Group:
    name: str
    script: str
    outputs: dict          # directory -> names written there, separated by spaces
    ignored: bool          # True: in .gitignore; False: kept committed
    reads: tuple = ()      # local golden dumps read, as paths under .local/golden
    after: tuple = ()      # group names that must run first
    why: str = ""


def _cases(area):
    return f"{CASES}/{area}"


GROUPS = (
    Group("dc-lists", "tests/oracle/doors_containers/make_lists.py",
          {".local/scratch/dc": "containersprites.txt doorsprites.txt moveablesprites.txt sprites_slim.jsonl windowsprites.txt"},
          False, ("tiles_dump",), why="local sprite lists for the door and container probes (under .local, never committed)"),
    Group("body", "tests/sim/gen_body.py", {_cases("body"): "moodles.jsonl rates.jsonl", _cases("skills"): "strength.jsonl xp.jsonl"}, True),
    Group("combat", "tests/sim/gen_combat.py", {_cases("combat"): "config.jsonl crit.jsonl jam.jsonl"}, True),
    Group("combat-wave", "tests/sim/gen_combat_wave.py", {_cases("combat"): "combatspeed.jsonl combatspeed2.jsonl combatspeedall.jsonl critranged.jsonl hit.jsonl hit2.jsonl hit3.jsonl hitpart.jsonl jam2.jsonl nutrition.jsonl phobia.jsonl weaponlevel.jsonl weather.jsonl"}, True,
          reads=("items_dump",), why="reads the weapon scripts from the newest item dump"),
    Group("fire-power-fluids", "tests/sim/gen_fire_power_fluids.py",
          {_cases("fire_power_fluids"): "all.jsonl drink.jsonl grid.jsonl reading.jsonl"}, True),
    Group("items", "tests/sim/gen_items.py", {_cases("items"): "capacity.jsonl room.jsonl transfer.jsonl weights.jsonl"}, True),
    Group("fluids", "tests/sim/gen_fluids.py", {_cases("items"): "fluids.jsonl"}, True),
    Group("food", "tests/sim/gen_food.py", {_cases("items"): "food_aging.jsonl food_fridge.jsonl food_state.jsonl food_state_all.jsonl food_weight.jsonl"}, True, ("items_dump",)),
    Group("wear", "tests/sim/gen_wear.py", {_cases("items"): "condition.jsonl drainable.jsonl"}, True),
    Group("floor", "tests/sim/gen_floor.py", {_cases("items"): "floor_room.jsonl"}, True),
    Group("eat", "tests/sim/gen_eat.py", {_cases("items"): "eat_base.jsonl eat_edges.jsonl eat_rot.jsonl eat_state.jsonl eat_traits.jsonl"}, True, ("items_dump",)),
    Group("injury", "tests/sim/gen_injury.py", {_cases("injury"): (
        "all.jsonl bandage.jsonl bandlife.jsonl bleeding.jsonl death.jsonl decay.jsonl elsewhere.jsonl first.jsonl general.jsonl "
        "injured.jsonl neck.jsonl painmood.jsonl rate.jsonl regen.jsonl regenbeside.jsonl weight.jsonl woundinf.jsonl")}, True),
    Group("move", "tests/sim/gen_move.py", {_cases("move"): (
        "adrenaline.jsonl bags.jsonl combined.jsonl endurance.jsonl legs.jsonl load.jsonl pain.jsonl shoes.jsonl sprint.jsonl torso.jsonl")}, True),
    Group("navigation", "tests/sim/gen_navigation.py", {_cases("navigation"): (
        "arena_animals.jsonl arena_blocks.jsonl arena_chunk_scan.jsonl arena_characters.jsonl arena_corner.jsonl arena_corner_solid.jsonl arena_cost_series.jsonl arena_diag_pieces.jsonl arena_failures.jsonl arena_farroom.jsonl "
        "arena_hairpin.jsonl arena_lines.jsonl arena_loops.jsonl arena_los_square.jsonl arena_los_tight.jsonl arena_los_wall.jsonl "
        "arena_open.jsonl arena_openings.jsonl arena_random.jsonl arena_rooms.jsonl arena_spiral.jsonl arena_stairs.jsonl arena_stairs_flights.jsonl arena_tie_hook.jsonl arena_ties.jsonl arena_vehicle_hulls.jsonl arena_vehicles.jsonl arena_walls.jsonl "
        "arena_window_hook.jsonl arena_window_pocket.jsonl "
        "map_distance.jsonl map_levels.jsonl map_openings.jsonl")}, True),
    Group("population", "tests/sim/gen_population.py", {_cases("population"): "dynamic.jsonl"}, True),
    Group("skills", "tests/sim/gen_skills.py", {_cases("skills"): (
        "climbpen.jsonl exercise.jsonl levels.jsonl mult.jsonl perkboost.jsonl perkmods.jsonl traitcap.jsonl traitmods.jsonl traitstate.jsonl")},
          True, why="trait names come from the committed tests/sim/cases/skills/trait_names.json"),
    Group("temperature", "tests/sim/gen_temperature.py", {_cases("temperature"): "air.jsonl core.jsonl moodle.jsonl mixed.jsonl nodes.jsonl static.jsonl trace.jsonl"}, True),
    Group("time", "tests/sim/gen_time.py", {_cases("time"): "age.jsonl calendar.jsonl long.jsonl midnight.jsonl nights.jsonl start.jsonl step.jsonl"}, True),
    Group("tunables", "tests/sim/gen_tunables.py", {_cases("tunables"): "live.jsonl start.jsonl"}, True),
    Group("zombies", "tests/sim/gen_zombies.py", {_cases("zombies"): "dynamic.jsonl lore.jsonl population.jsonl"}, True),
    Group("motion", "tests/oracle/motion/make_cases.py", {_cases("motion"): (
        "aim.jsonl gait.jsonl injury.jsonl limits.jsonl sight.jsonl sight2.jsonl terrain.jsonl turn.jsonl vars.jsonl")}, True),
    Group("noise", "tests/oracle/noise/make_cases.py", {_cases("noise"): (
        "attract.jsonl footsteps_variants.jsonl makers.jsonl reaction.jsonl steps.jsonl")}, True),
    # Pure functions of a local golden dump of the install's scripts (the dump is a plain listing, not a measurement).
    Group("clothing", "tests/sim/gen_clothing.py", {_cases("clothing"): "condition.jsonl defense.jsonl holes.jsonl layers.jsonl patches.jsonl"},
          True, ("items_dump",), why="item list from the items dump"),
    Group("crafting", "tests/sim/gen_crafting.py", {_cases("crafting"): "sample_evolved.tsv sample_evolved_full.tsv sample_recipes.tsv"},
          True, ("recipes_dump", "scripts_dump"), why="recipe list from the recipes and scripts dumps"),
    Group("vehicles", "tests/sim/gen_vehicles.py", {_cases("vehicles"): "part_ids.tsv sample_vehicles.tsv vehicle_all.tsv"},
          True, ("scripts_dump",), why="vehicle list from the scripts dump"),
    Group("doors-containers", "tests/sim/gen_doors_containers.py", {_cases("doors_containers"): (
        "all.jsonl barricade.jsonl containers.jsonl edges.jsonl sprites.jsonl")}, True, ("tiles_dump",), ("dc-lists",),
          "sprite lists from the tiles dump (through the dc-lists group)"),
    # Kept committed: measured by oracle probe runs (golden/sim), or a spec deliverable.
    Group("animals", "tests/sim/gen_animals.py", {_cases("animals"): (
        "birth.jsonl farming.jsonl geriatric.jsonl growth.jsonl health.jsonl needs.jsonl options.jsonl production.jsonl stages.jsonl")},
          False, ("sim/an0", "sim/farm1"), why="reads probe results of golden/sim (animal definitions, crop list)"),
    Group("loot", "tests/sim/gen_loot.py", {_cases("loot"): "corpses.jsonl decay.jsonl first_fill.jsonl options.jsonl"},
          False, ("sim/loot_s1", "sim/loot_s2", "sim/loot_opt", "sim/loot_rem", "sim/loot_corp"), why="records which (room, container) pairs the sampler runs of golden/sim covered"),
    Group("crops", "tests/sim/gen_crops.py", {"spec/data": "crop-stage-hours.tsv crop-yields.tsv"},
          False, ("sim/farm2",), why="statistical: 8 plantings per crop and month on the stock server (golden/sim/farm2)"),
    Group("traits", "tests/sim/gen_trait_table.py", {"spec/data": "traits-professions.tsv"},
          True, ("scripts_dump",), why="trait and profession names and costs come from the install; the measured effect column is written in the generator"),
)
BY_NAME = {g.name: g for g in GROUPS}


def output_paths(group):
    return [f"{directory}/{name}" for directory, names in group.outputs.items() for name in names.split()]


def golden_missing(root, group):
    """The golden runs this group reads (paths under .local/golden) that have no run folder."""
    return [dump for dump in group.reads if not list((root / ".local" / "golden" / dump).glob("2026*"))]


def with_prerequisites(names):
    ordered = []

    def add(name):
        for earlier in BY_NAME[name].after:
            add(earlier)
        if name not in ordered:
            ordered.append(name)
    for name in names:
        add(name)
    return [BY_NAME[n] for n in ordered]


def run_group(root, group):
    """Runs one generator with `root` as the repository root. Returns an error text, or None."""
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    done = subprocess.run([sys.executable, str(root / group.script)], cwd=root, env=env, capture_output=True, text=True)
    if done.returncode == 0:
        return None
    return f"{group.name}: {group.script} exited {done.returncode}: {(done.stderr or done.stdout).strip().splitlines()[-1:]}"


def generate(root, groups):
    problems = []
    for group in groups:
        missing = golden_missing(root, group)
        if missing:
            problems.append(f"{group.name}: needs a golden dump under .local/golden: {', '.join(missing)} (run its dump probe, see tools/oracle/README.md)")
            continue
        for directory in group.outputs:
            (root / directory).mkdir(parents=True, exist_ok=True)
        error = run_group(root, group)
        print(f"{'FAILED' if error else 'wrote '} {group.name}")
        if error:
            problems.append(error)
    return problems


def groups_to_write(everything):
    chosen = [g.name for g in GROUPS if g.ignored or everything]
    return with_prerequisites(chosen)


def groups_with_missing_files(root):
    wanted = [g.name for g in GROUPS if g.ignored and any(not (root / p).exists() for p in output_paths(g))]
    return with_prerequisites(wanted)


def ensure_present(root=ROOT):
    """For runners: make the ignored files that are missing. Returns True when everything is there afterwards."""
    root = Path(root)
    if not (root / "tools" / "regen_tables.py").exists():
        return True
    todo = groups_with_missing_files(root)
    if not todo:
        return True
    print(f"regen_tables: making missing generated files ({', '.join(g.name for g in todo)}); the command is `python3 tools/regen_tables.py`", file=sys.stderr)
    problems = generate(root, todo)
    for problem in problems:
        print(f"regen_tables: {problem}", file=sys.stderr)
    return not problems


def require(path, root=ROOT):
    """For a reader of one generated file: make it when it is missing; stop with the command to run when that cannot be done."""
    path = Path(path).resolve()
    try:
        relative = path.relative_to(Path(root).resolve()).as_posix()
    except ValueError:
        return
    ignored_outputs = {p for g in GROUPS if g.ignored for p in output_paths(g)}
    if relative not in ignored_outputs or path.exists():
        return
    if not ensure_present(root) or not path.exists():
        raise SystemExit(f"{relative} is a generated file and is missing. Make it with: python3 tools/regen_tables.py "
                         "(it needs the local golden dumps for some files; python3 tools/regen_tables.py --list shows which)")


def build_scratch_tree(root, dest):
    """A temporary repository root holding only the generators, their repo inputs and a link to the golden dumps."""
    for pattern in SUPPORT_GLOBS:
        for path in root.glob(pattern):
            copy_file(root, dest, path.relative_to(root))
    for relative in SUPPORT_FILES + tuple(g.script for g in GROUPS):
        copy_file(root, dest, Path(relative))
    (dest / ".local" / "scratch").mkdir(parents=True)
    golden = root / ".local" / "golden"
    if golden.exists():
        os.symlink(golden, dest / ".local" / "golden")


def copy_file(root, dest, relative):
    (dest / relative).parent.mkdir(parents=True, exist_ok=True)
    shutil.copy(root / relative, dest / relative)


def regenerate_into_temp(root, groups):
    """Runs the groups in a temporary tree. Returns (tree path, problems)."""
    tree = Path(tempfile.mkdtemp(prefix="pzr-regen-"))
    build_scratch_tree(root, tree)
    for group in groups:
        for directory in group.outputs:
            (tree / directory).mkdir(parents=True, exist_ok=True)
    problems = []
    for group in groups:
        missing = golden_missing(root, group)
        if missing:
            problems.append(f"{group.name}: skipped, no golden dump for {', '.join(missing)}")
            continue
        error = run_group(tree, group)
        if error:
            problems.append(error)
    return tree, problems


def same_bytes(a, b):
    return a.exists() and b.exists() and a.read_bytes() == b.read_bytes()


def compare_group(root, tree, group):
    """One line per problem; empty when every output of the group on disk equals what the generator writes."""
    lines = []
    for relative in output_paths(group):
        made, disk = tree / relative, root / relative
        if not made.exists():
            lines.append(f"{relative}: the generator did not write it")
        elif not disk.exists():
            lines.append(f"{relative}: missing on disk (run python3 tools/regen_tables.py)")
        elif made.read_bytes() != disk.read_bytes():
            lines.append(f"{relative}: differs from the generator output (run python3 tools/regen_tables.py{'' if group.ignored else ' --all'})")
    return lines


def unmanaged_files(root):
    """Files in an ignored output directory that no group writes and that are not listed as hand-written."""
    known = {p for g in GROUPS for p in output_paths(g)} | set(HAND_WRITTEN)
    found = []
    for directory, extensions in ignore_patterns():
        for path in sorted((root / directory).glob("*")) if (root / directory).is_dir() else []:
            relative = path.relative_to(root).as_posix()
            if path.suffix in extensions and relative not in known:
                found.append(relative)
    return found


def shared_directories():
    """Directories that also hold kept (committed) outputs: only exact file names may be ignored there."""
    return {directory for g in GROUPS if not g.ignored for directory in g.outputs}


def ignore_patterns():
    """[(directory, {extensions})] for the ignored groups whose directory holds nothing else that is kept."""
    shared = shared_directories()
    table = {}
    for group in GROUPS:
        if group.ignored:
            for directory, names in group.outputs.items():
                if directory not in shared:
                    table.setdefault(directory, set()).update(Path(n).suffix for n in names.split())
    return sorted(table.items())


def exact_ignored_files():
    """Ignored outputs in a directory that also holds kept files: listed one by one."""
    shared = shared_directories()
    return sorted(
        f"{directory}/{name}"
        for group in GROUPS if group.ignored
        for directory, names in group.outputs.items() if directory in shared
        for name in names.split()
    )


def gitignore_block():
    lines = [BLOCK_BEGIN]
    for directory, extensions in ignore_patterns():
        lines += [f"/{directory}/*{ext}" for ext in sorted(extensions)]
    lines += [f"/{path}" for path in exact_ignored_files()]
    lines += [f"!/{path}" for path in HAND_WRITTEN]
    lines.append(BLOCK_END)
    return "\n".join(lines) + "\n"


def current_block(text):
    if BLOCK_BEGIN not in text or BLOCK_END not in text:
        return None
    start = text.index(BLOCK_BEGIN)
    end = text.index(BLOCK_END) + len(BLOCK_END)
    return text[start:end] + "\n"


def write_gitignore(root):
    path = root / GITIGNORE
    text = path.read_text()
    if text and not text.endswith("\n"):
        text += "\n"
    old = current_block(text)
    new = gitignore_block()
    path.write_text(text.replace(old, new) if old else text + new)
    print(f"{GITIGNORE}: managed block {'updated' if old else 'added'} ({new.count(chr(10)) - 2} patterns)")


def gitignore_problem(root):
    text = (root / GITIGNORE).read_text()
    if current_block(text) != gitignore_block():
        return f"{GITIGNORE}: the managed block is missing or out of date (run python3 tools/regen_tables.py --write-gitignore)"
    return None


def check(root, twice):
    groups = with_prerequisites([g.name for g in GROUPS])
    first, problems = regenerate_into_temp(root, groups)
    trees = [first]
    if twice:
        second, more = regenerate_into_temp(root, groups)
        trees.append(second)
        problems += [p for p in more if p not in problems]
    failures = [p for p in problems if "skipped" not in p]
    notes = [p for p in problems if "skipped" in p]
    for group in groups:
        lines = compare_group(root, first, group) if not golden_missing(root, group) else []
        if twice and not golden_missing(root, group):
            lines += [f"{p}: differs between two regenerations" for p in output_paths(group) if not same_bytes(trees[0] / p, trees[1] / p)]
        verdict = "ok" if not lines else ("DIFFERS" if group.ignored else "differs (kept file; informational)")
        print(f"{'ignored' if group.ignored else 'kept   '} {group.name:18} {verdict}")
        for line in lines:
            print(f"    {line}")
            if group.ignored:
                failures.append(line)
    for path in unmanaged_files(root):
        failures.append(f"{path}: in a generated directory but written by no group (add it to HAND_WRITTEN in tools/regen_tables.py, or to a group)")
    problem = gitignore_problem(root)
    if problem:
        failures.append(problem)
    for tree in trees:
        shutil.rmtree(tree, ignore_errors=True)
    for line in notes + failures:
        print(f"  {line}")
    print("regen_tables check:", "FAILED" if failures else "ok")
    return 1 if failures else 0


def list_groups(root):
    for group in GROUPS:
        paths = output_paths(group)
        needs = ",".join(group.reads) or "-"
        print(f"{'ignored' if group.ignored else 'kept   '} {group.name:18} {len(paths):3} files  reads {needs:28} {group.script}")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--missing", action="store_true", help="write only groups with a missing file")
    parser.add_argument("--check", action="store_true", help="regenerate into a temporary tree and compare with disk")
    parser.add_argument("--twice", action="store_true", help="with --check: regenerate twice and compare the two runs")
    parser.add_argument("--list", action="store_true", help="list the groups")
    parser.add_argument("--all", action="store_true", help="also rewrite the groups that stay committed")
    parser.add_argument("--write-gitignore", action="store_true", help="rewrite the managed block of .gitignore")
    parser.add_argument("--root", default=str(ROOT), help="repository root (default: this repository)")
    args = parser.parse_args(argv)
    root = Path(args.root)
    if args.list:
        list_groups(root)
        return 0
    if args.write_gitignore:
        write_gitignore(root)
        return 0
    if args.check:
        return check(root, args.twice)
    if args.missing:
        return 0 if ensure_present(root) else 1
    problems = generate(root, groups_to_write(args.all))
    for problem in problems:
        print(f"  {problem}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
