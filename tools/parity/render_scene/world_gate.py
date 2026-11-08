#!/usr/bin/env python3
"""The world gate (docs/design/world.md section 5, step W0): proves a change to the world layer altered no frame.

    python3 tools/parity/render_scene/world_gate.py capture NAME [--only FOLDER ...] [--timeout-s N]
    python3 tools/parity/render_scene/world_gate.py compare BASELINE NEW [--by-pixels] [--max-squares N] [--confined X0,Y0,X1,Y1 ...]
    python3 tools/parity/render_scene/world_gate.py twice NAME            # capture NAME-a and NAME-b, require them identical
    python3 tools/parity/render_scene/world_gate.py --self-test

`capture` builds `vanilla_offscreen` once, then runs every probe of `scenario.toml` that calls it (the cut-away scenes, the main
scene list, and the four erosion surveys: January, April, October and clock 90) with `--software`, so the adapter is the same on
every machine and run. On a machine with no 64-bit software Vulkan driver (this one: only a 32-bit lavapipe is installed) the
first probe falls back to the automatic adapter, `gate.json` says so with the adapter's name, and `compare` reports captures made
by different adapters as different. Output goes into `.local/engine/world_gate/NAME/<folder>/` (the folder name is the probe's own `--out` folder).
The probe command lines are read from `scenario.toml`, never copied here, so a probe added there is gated too. The binary that ran is
copied next to the pictures and its hash recorded in `gate.json`.

`compare` lists, for every shot, whether the picture and the object lists changed:
  * the picture: `screenshot_sha256` of the sidecar `<shot>.json` (and the real hash of the PNG file, which must agree with it);
    with `--by-pixels` the decoded pixels are compared instead, which is the fallback if an adapter were not deterministic;
  * the object lists: the whole `<shot>.squares.json` (the objects of the squares around the player, with lifts and cut flags),
    byte for byte, and for a difference every square (x, y, z) and table that differs;
  * shots or folders present in only one of the two captures.
Nothing else in the sidecar is compared (it holds run times). Exit status 0 only when nothing differs.

`--confined X0,Y0,X1,Y1` (repeatable; x and y inclusive, any level) is for a step that is meant to change a known region (the basement
stairs, an access stamp): the differing squares of every squares file are then listed by region, and the exit status is 0 when every
differing square lies in one of the boxes and the pictures differ only in shots whose squares file or window reaches a box. A square
outside every box is printed and fails the run.

The gate is a second guard next to the limits of `compare.py`, which must not move either.
"""
import argparse
import hashlib
import json
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner import workspace  # noqa: E402

HERE = Path(__file__).resolve().parent
SCENARIO = HERE / "scenario.toml"
# The gate's captures are under the engine output folder, .local/engine/new/world_gate.
GATE_ROOT = workspace.engine_out_dir(ROOT) / "world_gate"
EXAMPLE = "vanilla_offscreen"
PACKAGE = "pz-render-vanilla"
GATE_FILE = "gate.json"
BINARY_FILE = EXAMPLE
SQUARES_SUFFIX = ".squares.json"
SOFTWARE_FLAG = "--software"
DEFAULT_TIMEOUT_S = 1800
EXIT_CHECKS_FAILED = 1  # the example's own sidecar checks; it still writes every file
EXIT_FAILED_TO_START = 2
SQUARE_TABLES = ("squares", "lifts", "cuts")  # tables of a squares file: rows start with x, y, z
DEFAULT_MAX_SQUARES_SHOWN = 12


def sha256_file(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


# ----------------------------------------------------------------------------------------------------------------------------
# capture


def offscreen_probes():
    """The probe command lines of scenario.toml that run the offscreen example, as argument lists after the `--`."""
    scenario = tomllib.loads(SCENARIO.read_text())
    probes = []
    for line in scenario["runner"]["probes"]:
        words = shlex.split(line.replace("{engine_out}", str(workspace.engine_out_dir(ROOT))))
        if EXAMPLE not in words or "--" not in words:
            continue
        probes.append(words[words.index("--") + 1:])
    return probes


def option_value(args, flag):
    return args[args.index(flag) + 1] if flag in args else None


def probe_folder_name(args):
    return Path(option_value(args, "--out")).name


def with_out_and_adapter(args, out, software):
    """The probe's arguments with `--out` pointed at the gate's folder and the adapter chosen (software, or automatic)."""
    args = [arg for arg in args if arg != SOFTWARE_FLAG]
    args[args.index("--out") + 1] = str(out)
    if software:
        args.append(SOFTWARE_FLAG)
    return args


def build_example():
    """Builds the example in release mode and returns the path of the executable cargo reports."""
    command = workspace.with_manifest_path(
        ["cargo", "build", "-p", PACKAGE, "--release", "--example", EXAMPLE, "--message-format=json"])
    result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    if result.returncode != 0:
        sys.exit(f"cargo build failed:\n{result.stderr[-3000:]}")
    for line in result.stdout.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        target = message.get("target", {})
        if message.get("reason") == "compiler-artifact" and target.get("name") == EXAMPLE and message.get("executable"):
            return Path(message["executable"])
    sys.exit(f"cargo did not report an executable for the example {EXAMPLE}")


def run_probe(binary, args, out, timeout_s, software):
    out.mkdir(parents=True, exist_ok=True)
    log = out.parent / f"{out.name}.log"
    started = time.time()
    with open(log, "w") as log_file:
        result = subprocess.run([str(binary), *with_out_and_adapter(args, out, software)], cwd=ROOT, stdout=log_file,
                                stderr=subprocess.STDOUT, timeout=timeout_s)
    return {"folder": out.name, "exit_code": result.returncode, "seconds": round(time.time() - started, 1),
            "arguments": args, "software": software, "adapter": adapter_line(log)}


def adapter_line(log):
    """The `adapter: NAME (BACKEND)` line the example prints, so a capture says what drew it."""
    for line in Path(log).read_text(errors="replace").splitlines():
        if line.startswith("adapter: "):
            return line[len("adapter: "):]
    return None


def no_software_adapter(run, log):
    """The example found no Vulkan software adapter (a machine without a 64-bit lavapipe)."""
    return run["exit_code"] == EXIT_FAILED_TO_START and "no Vulkan adapter" in Path(log).read_text(errors="replace")


def capture(name, only, timeout_s, binary=None, software=True):
    """Runs the selected probes into a new capture; `binary` is a built example to reuse (else one is built).

    `software` asks for the software adapter. Where the machine has none (no 64-bit lavapipe), the first probe falls back to the
    automatic adapter, the capture says so in `gate.json`, and `compare` refuses to compare captures made by different adapters."""
    target = GATE_ROOT / name
    if target.exists():
        sys.exit(f"{target} exists: choose a new name (a baseline is never overwritten)")
    probes = [args for args in offscreen_probes() if not only or probe_folder_name(args) in only]
    if not probes:
        sys.exit("no probe selected")
    binary = binary or build_example()
    target.mkdir(parents=True)
    kept_binary = target / BINARY_FILE
    shutil.copy2(binary, kept_binary)
    runs = []
    for args in probes:
        folder = target / probe_folder_name(args)
        run = run_probe(kept_binary, args, folder, timeout_s, software)
        if software and no_software_adapter(run, target / f"{folder.name}.log"):
            software = False
            print("no software adapter on this machine: using the automatic adapter", flush=True)
            run = run_probe(kept_binary, args, folder, timeout_s, software)
        runs.append(run)
        print(f"{run['folder']}: exit {run['exit_code']} in {run['seconds']} s", flush=True)
        if run["exit_code"] not in (0, EXIT_CHECKS_FAILED):
            sys.exit(f"{run['folder']}: the example failed (exit {run['exit_code']}); see {target / (run['folder'] + '.log')}")
    gate = {"format": "pzr-world-gate/1", "name": name, "binary_sha256": sha256_file(kept_binary), "software": software,
            "runs": runs}
    (target / GATE_FILE).write_text(json.dumps(gate, indent=1) + "\n")
    shots = sum(len(shots_of(target / run["folder"])) for run in runs)
    print(f"captured {shots} shots into {target} ({'software' if software else 'automatic'} adapter)")
    return target, software


# ----------------------------------------------------------------------------------------------------------------------------
# reading a capture


def shots_of(folder):
    """The shot names of a probe folder: every `<shot>.png`."""
    return sorted(path.stem for path in Path(folder).glob("*.png"))


def folders_of(capture_dir):
    return sorted(path.name for path in Path(capture_dir).iterdir() if path.is_dir())


def sidecar_hash(folder, shot):
    path = Path(folder) / f"{shot}.json"
    if not path.exists():
        return None
    return json.loads(path.read_text()).get("screenshot_sha256")


def squares_rows(path):
    """Each table of a squares file as {(x, y, z): row}, plus the scene and the format."""
    data = json.loads(Path(path).read_text())
    tables = {}
    for table in SQUARE_TABLES:
        rows = data.get(table, [])
        tables[table] = {tuple(row[:3]): row for row in rows}
    return tables


# ----------------------------------------------------------------------------------------------------------------------------
# compare


def pixels_differ(path_a, path_b):
    """The number of pixels that differ between two pictures (every pixel when their sizes differ)."""
    import numpy
    from PIL import Image

    a = numpy.asarray(Image.open(path_a).convert("RGBA"))
    b = numpy.asarray(Image.open(path_b).convert("RGBA"))
    if a.shape != b.shape:
        return max(a.shape[0] * a.shape[1], b.shape[0] * b.shape[1])
    return int((a != b).any(axis=2).sum())


def describe_pixel_difference(path_a, path_b):
    try:
        return f"{pixels_differ(path_a, path_b)} pixels differ"
    except Exception as error:  # a file that is not a picture: the hash difference stands alone
        return f"pixels not comparable ({error.__class__.__name__})"


def compare_picture(folder_a, folder_b, shot, by_pixels):
    """None when the picture is unchanged, else a sentence saying how it differs."""
    png_a, png_b = Path(folder_a) / f"{shot}.png", Path(folder_b) / f"{shot}.png"
    stated_a, stated_b = sidecar_hash(folder_a, shot), sidecar_hash(folder_b, shot)
    for label, png, stated in (("baseline", png_a, stated_a), ("new", png_b, stated_b)):
        if stated is not None and sha256_file(png) != stated:
            return f"the {label} sidecar's screenshot_sha256 does not match its PNG file (a corrupt capture)"
    if by_pixels:
        count = pixels_differ(png_a, png_b)
        return f"{count} pixels differ" if count else None
    if sha256_file(png_a) == sha256_file(png_b):
        return None
    return f"picture hash differs ({sha256_file(png_a)[:12]} -> {sha256_file(png_b)[:12]}); {describe_pixel_difference(png_a, png_b)}"


def square_differences(path_a, path_b):
    """Sentences for every square (and table) whose row differs between two squares files, and for any other field."""
    tables_a, tables_b = squares_rows(path_a), squares_rows(path_b)
    lines = []
    for table in SQUARE_TABLES:
        rows_a, rows_b = tables_a[table], tables_b[table]
        for place in sorted(rows_a.keys() | rows_b.keys()):
            row_a, row_b = rows_a.get(place), rows_b.get(place)
            if row_a == row_b:
                continue
            where = "(%d, %d, %d)" % place
            if row_a is None:
                lines.append(f"{table} {where}: only in the new capture: {row_b[3:]}")
            elif row_b is None:
                lines.append(f"{table} {where}: only in the baseline: {row_a[3:]}")
            else:
                lines.append(f"{table} {where}: {row_a[3:]} -> {row_b[3:]}")
    if not lines:
        lines.append("the files differ but every square row is equal (a field outside the tables changed)")
    return lines


def compare_squares(folder_a, folder_b, shot):
    """None when the squares file is byte-equal, else the per-square differences."""
    file_a, file_b = Path(folder_a) / f"{shot}{SQUARES_SUFFIX}", Path(folder_b) / f"{shot}{SQUARES_SUFFIX}"
    if not file_a.exists() and not file_b.exists():
        return None
    if file_a.exists() != file_b.exists():
        return ["squares file only in the " + ("baseline" if file_a.exists() else "new capture")]
    if file_a.read_bytes() == file_b.read_bytes():
        return None
    return square_differences(file_a, file_b)


def adapters_of(capture_dir):
    """The adapter names a capture recorded, one per probe folder (empty for a capture without gate.json)."""
    gate = Path(capture_dir) / GATE_FILE
    if not gate.exists():
        return {}
    return {run["folder"]: run.get("adapter") for run in json.loads(gate.read_text())["runs"]}


def compare_captures(baseline, new, by_pixels=False):
    """Returns (shots_compared, findings); a finding is (folder, shot, [sentences])."""
    findings = []
    adapters_a, adapters_b = adapters_of(baseline), adapters_of(new)
    for folder in sorted(adapters_a.keys() & adapters_b.keys()):
        if adapters_a[folder] != adapters_b[folder]:
            findings.append((folder, "", [f"drawn by another adapter: {adapters_a[folder]} / {adapters_b[folder]}"]))
    folders_a, folders_b = folders_of(baseline), folders_of(new)
    for folder in sorted(set(folders_a) ^ set(folders_b)):
        findings.append((folder, "", ["folder only in the " + ("baseline" if folder in folders_a else "new capture")]))
    compared = 0
    for folder in sorted(set(folders_a) & set(folders_b)):
        dir_a, dir_b = Path(baseline) / folder, Path(new) / folder
        shots_a, shots_b = set(shots_of(dir_a)), set(shots_of(dir_b))
        for shot in sorted(shots_a ^ shots_b):
            findings.append((folder, shot, ["shot only in the " + ("baseline" if shot in shots_a else "new capture")]))
        for shot in sorted(shots_a & shots_b):
            compared += 1
            sentences = []
            picture = compare_picture(dir_a, dir_b, shot, by_pixels)
            if picture:
                sentences.append("picture: " + picture)
            squares = compare_squares(dir_a, dir_b, shot)
            if squares:
                sentences.extend("squares " + line for line in squares)
            if sentences:
                findings.append((folder, shot, sentences))
    return compared, findings


def resolve(name_or_path):
    path = Path(name_or_path)
    if path.is_dir():
        return path
    return GATE_ROOT / name_or_path


def print_findings(compared, findings, max_squares):
    for folder, shot, sentences in findings:
        print(f"DIFF {folder}/{shot}" if shot else f"DIFF {folder}")
        squares = [s for s in sentences if s.startswith("squares ")]
        for sentence in sentences:
            if not sentence.startswith("squares "):
                print(f"    {sentence}")
        for sentence in squares[:max_squares]:
            print(f"    {sentence}")
        if len(squares) > max_squares:
            print(f"    ... and {len(squares) - max_squares} more squares")
    changed_shots = len({(folder, shot) for folder, shot, _ in findings})
    verdict = "IDENTICAL" if not findings else "DIFFERENT"
    print(f"{verdict}: {compared} shots compared, {changed_shots} differ")


SQUARE_SENTENCE = re.compile(r"^squares \w+ \((-?\d+), (-?\d+), (-?\d+)\)")


def differing_places(findings):
    """Every (x, y, z) named by a squares sentence of the findings, with the shot it was found in."""
    places = {}
    for folder, shot, sentences in findings:
        for sentence in sentences:
            match = SQUARE_SENTENCE.match(sentence)
            if match:
                places.setdefault(tuple(int(g) for g in match.groups()), []).append(f"{folder}/{shot}")
    return places


def parse_box(text):
    x0, y0, x1, y1 = (int(part) for part in text.split(","))
    return x0, y0, x1, y1


def in_any_box(place, boxes):
    x, y, _ = place
    return any(x0 <= x <= x1 and y0 <= y <= y1 for x0, y0, x1, y1 in boxes)


def report_confinement(findings, boxes):
    """Prints where the squares differ and returns True when every differing square lies in a box."""
    places = differing_places(findings)
    outside = sorted(place for place in places if not in_any_box(place, boxes))
    for box in boxes:
        inside = [place for place in places if in_any_box(place, [box])]
        if inside:
            xs, ys = [p[0] for p in inside], [p[1] for p in inside]
            print(f"box {box}: {len(inside)} differing squares, x {min(xs)}..{max(xs)}, y {min(ys)}..{max(ys)}")
    for place in outside:
        print(f"OUTSIDE every box: {place} in {', '.join(places[place][:3])}")
    print(f"{len(places)} distinct differing squares, {len(outside)} outside the boxes")
    return not outside


def run_compare(baseline, new, by_pixels, max_squares, boxes=()):
    compared, findings = compare_captures(resolve(baseline), resolve(new), by_pixels)
    print_findings(compared, findings, max_squares)
    if boxes:
        return 0 if compared and report_confinement(findings, boxes) else 1
    return 0 if not findings and compared else 1


def run_twice(name, only, timeout_s):
    binary = build_example()  # built once, so both captures run the same program
    first, software = capture(f"{name}-a", only, timeout_s, binary)
    second, _ = capture(f"{name}-b", only, timeout_s, binary, software)
    return run_compare(str(first), str(second), False, DEFAULT_MAX_SQUARES_SHOWN)


# ----------------------------------------------------------------------------------------------------------------------------
# self test


def write_shot(folder, shot, picture_bytes, squares):
    Path(folder).mkdir(parents=True, exist_ok=True)
    (Path(folder) / f"{shot}.png").write_bytes(picture_bytes)
    sidecar = {"screenshot_sha256": hashlib.sha256(picture_bytes).hexdigest(), "run_seconds": time.time()}
    (Path(folder) / f"{shot}.json").write_text(json.dumps(sidecar))
    document = {"format": "pzr-squares/1", "scene": shot, "squares": squares, "lifts": [], "cuts": []}
    (Path(folder) / f"{shot}{SQUARES_SUFFIX}").write_text(json.dumps(document))


def self_test():
    with tempfile.TemporaryDirectory() as temp:
        base, same, other = (Path(temp) / name for name in ("base", "same", "other"))
        squares = [[1, 2, 0, "floor|wall"], [1, 3, 0, "floor"]]
        for capture_dir in (base, same):
            write_shot(capture_dir / "folder", "shot", b"picture one", squares)
        compared, findings = compare_captures(base, same)
        assert compared == 1 and not findings, "two identical captures must compare identical"
        write_shot(other / "folder", "shot", b"picture one", [[1, 2, 0, "floor|wall"], [1, 3, 0, "floor+grass"]])
        _, findings = compare_captures(base, other)
        assert findings and any("(1, 3, 0)" in s and "floor+grass" in s for s in findings[0][2]), \
            "changing one sprite of one square must be reported with its position"
        write_shot(other.with_name("pic") / "folder", "shot", b"picture two", squares)
        _, findings = compare_captures(base, other.with_name("pic"))
        assert findings and findings[0][2][0].startswith("picture:"), "a changed picture must be reported"
        write_shot(base / "folder", "extra", b"x", squares)
        _, findings = compare_captures(base, same)
        assert any(shot == "extra" for _, shot, _ in findings), "a missing shot must be reported"
        (same / "folder" / "shot.png").write_bytes(b"tampered")
        _, findings = compare_captures(same, base)
        assert any("does not match" in s for _, _, ss in findings for s in ss), "a corrupt capture must be reported"
        _, findings = compare_captures(base, other)
        assert report_confinement(findings, [(1, 3, 1, 3)]), "a difference inside a box is confined"
        assert not report_confinement(findings, [(5, 5, 6, 6)]), "a difference outside every box fails"
    print("world_gate self-test: ok")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true")
    commands = parser.add_subparsers(dest="command")
    capture_parser = commands.add_parser("capture")
    capture_parser.add_argument("name")
    capture_parser.add_argument("--only", nargs="*", default=[], help="probe output folders to run (default: all)")
    capture_parser.add_argument("--timeout-s", type=int, default=DEFAULT_TIMEOUT_S)
    twice_parser = commands.add_parser("twice")
    twice_parser.add_argument("name")
    twice_parser.add_argument("--only", nargs="*", default=[])
    twice_parser.add_argument("--timeout-s", type=int, default=DEFAULT_TIMEOUT_S)
    compare_parser = commands.add_parser("compare")
    compare_parser.add_argument("baseline", help="a capture name under .local/engine/world_gate/ or a folder")
    compare_parser.add_argument("new")
    compare_parser.add_argument("--by-pixels", action="store_true", help="compare decoded pixels, not the picture hash")
    compare_parser.add_argument("--max-squares", type=int, default=DEFAULT_MAX_SQUARES_SHOWN)
    compare_parser.add_argument("--confined", action="append", default=[], type=parse_box, metavar="X0,Y0,X1,Y1",
                                help="a box the differing squares must lie in (repeatable)")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.command == "capture":
        capture(args.name, args.only, args.timeout_s)
        return 0
    if args.command == "twice":
        return run_twice(args.name, args.only, args.timeout_s)
    if args.command == "compare":
        return run_compare(args.baseline, args.new, args.by_pixels, args.max_squares, args.confined)
    parser.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())
