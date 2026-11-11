#!/usr/bin/env python3
"""Compares the options of the engine with the recorded runs of the stock client (harness ui_options; interface step U5).

    python3 tools/parity/ui_options/compare.py --engine DIR [--expected FILE] [--ui-runs DIR]
    python3 tools/parity/ui_options/compare.py --self-test

DIR holds what the two programs of the harness wrote (README): `rules/` from `ui_options_probe` (`mod_output.jsonl`, `client.log`, `client_options.ini`) and `flow/` from
`menu_input_probe` (`options_tab1.png` .. `options_tab7.png`, `client_options.ini`, `keysB42.ini`). The stock side is the recorded runs under `.local/ui` (never
committed). Four checks:

1. the verdict of every rule of `tests/oracle/ui/check_C.py` in `RULES` (options O1 to O16, the core members N1 to N6) on the engine
   run against the verdict on the stock runs (the checker is run on each run folder);
2. the rows of the extra probe `C_options_misc.lua` (the small names of the options step) against the stock's, tag by tag;
3. the files the options screen visit wrote: `options.ini` after ACCEPT against the stock's (the personal text colour is a random colour in the stock and is not compared),
   and `keysB42.ini`, byte for byte;
4. the pictures of the seven tabs, painted over the stock's own backdrop, against the stock's pictures (RMSE and changed pixels outside the logo, the limits below);
5. the layout after the window is resized from 1280 by 720 to 1920 by 1080: the position and size of every element of the interface against the stock's own run that changes its window
   size at run time (`resize/report.jsonl` against the newest `georesize-*` run of `tests/oracle/ui/probes/U5_menu_geometry.lua`), the visible elements exactly.

`--expected FILE` (default `expected.txt` beside this script) lists rules the harness cannot judge yet, one per line: `<rule> | until <what>`. A listed rule that the engine
judges as the stock does is stale and fails the run. Exit status 0: no unexcused difference; 1: differences; 3: engine files or stock runs missing (blocked).
Python 3.11+ with Pillow and numpy.
"""
import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
UI_RUNS = ROOT / ".local" / "ui"
CHECKER = ROOT / "tests" / "oracle" / "ui" / "check_C.py"
BLOCKED = 3
# The rules of check_C.py this harness judges.
RULES = (
    "O1", "O3", "O3t", "O4", "O5r", "O7f", "O8a", "O8b", "O8c", "O8d", "O8e", "O9", "O11", "O14", "O15", "O15w", "O16", "O16b",
    "N1", "N2", "N4", "N4b", "N5", "N6",
)
# The stock runs that hold the probes, newest rule first (the first run that observes a rule gives its verdict).
STOCK_PROBE_FOLDERS = ("s1-probes-*", "s5-probes-*", "s4-probes-*", "s6-probes-*")
# The extra probe of the step: its rows are compared tag by tag.
MISC_SCRIPT = "C_options_misc.lua"
# The stock's rows that hold paths of its own scratch folder or a random colour, and how each is compared.
MISC_PATH_TAGS = {"u5_settings_folder": "folder", "u5_mod_dirs": "first"}
MISC_RANDOM_KEYS = {"u5_derived": ("getMpTextColor",)}  # a random colour in the stock
# The line of options.ini that holds a random colour in the stock (the personal text colour of the multiplayer tab is picked at random when none is stored).
RANDOM_OPTION_LINES = ("mpTextColor=",)
# The logo is drawn by the menu with a fade that follows the frame time of the run: left out of the pictures (x, y, width, height).
LOGO_BOX = (0, 0, 450, 300)
# The limits of the pictures, by tab: RMSE in percent of the full range, changed pixels (a channel differing by more than 16 of 255) in percent. Measured: tabs 1 to 5
# 0.42 to 0.48 and 0.003 to 0.02; the controller tab 1.48 and 0.59 (the two buttons that need a controller, the shading of the triggers); the multiplayer tab 1.15 and
# 0.11 (the random colour box).
PICTURE_LIMITS = {
    1: (1.0, 0.1), 2: (1.0, 0.1), 3: (1.0, 0.1), 4: (1.0, 0.1), 5: (1.0, 0.1), 6: (2.0, 1.0), 7: (2.0, 0.2),
}
CHANGED_CHANNEL_DIFFERENCE = 16


def run_checker(run_dir, census=None):
    """{rule: (status, message)} of check_C.py on a run folder; the checker's own failure is a difference of the whole run."""
    with tempfile.TemporaryDirectory() as scratch:
        out = Path(scratch) / "rules.json"
        command = [sys.executable, str(CHECKER), str(run_dir), "--json", str(out)]
        if census:
            command += ["--census", str(census)]
        done = subprocess.run(command, capture_output=True, text=True)
        if not out.is_file():
            last = (done.stderr.strip().splitlines() or ["no output"])[-1]
            raise RuntimeError(f"check_C.py stopped on {run_dir}: {last}")
        return {row["rule"]: (row["status"], row["message"]) for row in json.loads(out.read_text())}


def stock_verdicts(ui_runs):
    """The stock's verdict per rule: the first run of STOCK_PROBE_FOLDERS (newest first) that observes it."""
    merged = {}
    for pattern in STOCK_PROBE_FOLDERS:
        for folder in sorted(ui_runs.glob(pattern), reverse=True):
            if not (folder / "mod_output.jsonl").is_file():
                continue
            for rule, (status, message) in run_checker(folder).items():
                if status != "NOT-OBSERVED" and merged.get(rule, ("NOT-OBSERVED", ""))[0] == "NOT-OBSERVED":
                    merged[rule] = (status, message)
                else:
                    merged.setdefault(rule, (status, message))
    return merged


def read_expected(path):
    expected = {}
    for number, raw in enumerate(Path(path).read_text().splitlines(), 1):
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        key, bar, reason = (part.strip() for part in line.partition("|"))
        if not bar or not reason.startswith("until"):
            raise ValueError(f"{path}:{number}: expected `<rule> | until <what>`, got {raw!r}")
        expected[key] = reason
    return expected


def compare_rules(ours, stock, expected, rules=RULES):
    """The differences of the verdicts, the excused rules seen, and the stale entries of the expected list."""
    differences, excused, stale = [], set(), []
    for rule in rules:
        got = ours.get(rule, ("NOT-OBSERVED", "no row"))
        want = stock.get(rule, ("NOT-OBSERVED", "not in the stock runs"))
        if rule in expected:
            excused.add(rule)
            if got[0] != "NOT-OBSERVED" and got[0] == want[0]:
                stale.append(rule)
            continue
        if got[0] != want[0]:
            differences.append(f"verdict {rule}: stock {want[0]}, engine {got[0]}: {got[1][:170]}")
    return differences, excused, stale


def rows_of(path, script):
    """{tag: data} of the probe rows a script wrote (the last row of a tag wins)."""
    rows, current = {}, None
    for line in Path(path).read_text().splitlines():
        row = json.loads(line)
        if row.get("kind") == "script_start":
            current = row["script"]
        elif row.get("kind") == "probe" and current == script:
            rows[row["tag"]] = row["d"]
    return rows


def same_number(a, b):
    return abs(a - b) <= 1e-6 * max(1.0, abs(a), abs(b))


def same_data(a, b):
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(same_data(a[k], b[k]) for k in a)
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(same_data(x, y) for x, y in zip(a, b))
    if isinstance(a, (int, float)) and isinstance(b, (int, float)) and not isinstance(a, bool) and not isinstance(b, bool):
        return same_number(a, b)
    return a == b


def tail_of(path_text):
    return path_text.rsplit("/", 1)[-1] if isinstance(path_text, str) else path_text


def compare_misc(ours, stock):
    """The rows of the extra probe: the paths are compared by their last part, the lists of mods by their kind, the random colour by its shape."""
    differences = []
    for tag, want in stock.items():
        got = ours.get(tag)
        if got is None:
            differences.append(f"misc row {tag}: the engine wrote none")
            continue
        got, want = dict(got) if isinstance(got, dict) else got, dict(want) if isinstance(want, dict) else want
        if tag in MISC_PATH_TAGS:
            key = MISC_PATH_TAGS[tag]
            if tag == "u5_mod_dirs":
                got.pop(key, None), want.pop(key, None)
                want["n"] = want["len"] = got["n"] = got["len"] = 0  # the stock's mods folder holds the mod that drives the run
            else:
                got[key], want[key] = tail_of(got[key]), tail_of(want[key])
        for key in MISC_RANDOM_KEYS.get(tag, ()):
            got.pop(key, None), want.pop(key, None)
        if tag == "u5_sandbox_presets":
            got.pop("text", None), want.pop("text", None)
        if not same_data(want, got):
            differences.append(f"misc row {tag}: stock {json.dumps(want)[:160]} engine {json.dumps(got)[:160]}")
    return differences


def compare_option_files(ours_text, stock_text):
    """options.ini after ACCEPT: the same lines, in the same order, but for the random colour line."""
    def kept(text):
        return [line for line in text.replace("\r\n", "\n").split("\n") if not line.startswith(RANDOM_OPTION_LINES)]
    a, b = kept(stock_text), kept(ours_text)
    if a == b:
        return []
    out = []
    for number, (want, got) in enumerate(zip(a, b), 1):
        if want != got:
            out.append(f"options.ini line {number}: stock {want!r}, engine {got!r}")
    if len(a) != len(b):
        out.append(f"options.ini has {len(b)} lines, the stock's {len(a)}")
    return out


def picture_numbers(stock_path, ours_path):
    from PIL import Image
    import numpy as np
    a = np.asarray(Image.open(stock_path).convert("RGB")).astype(int)
    b = np.asarray(Image.open(ours_path).convert("RGB")).astype(int)
    if a.shape != b.shape:
        return None
    keep = np.ones(a.shape[:2], bool)
    x, y, w, h = LOGO_BOX
    keep[y:y + h, x:x + w] = False
    difference = np.abs(a - b)
    rmse = float(np.sqrt((difference[keep] ** 2).mean()) / 255 * 100)
    changed = float(((difference.max(axis=2) > CHANGED_CHANNEL_DIFFERENCE) & keep).sum() / keep.sum() * 100)
    return rmse, changed


def newest_stock_visit(ui_runs):
    """The newest stock run of the options screen visit: a folder with the seven tab pictures, the options file and the key file."""
    for folder in sorted(ui_runs.glob("options[0-9]*-*"), reverse=True):
        if (folder / "shots" / "options_tab7.png").is_file() and (folder / "client_options.ini").is_file() and (folder / "client_Lua" / "keysB42.ini").is_file():
            return folder
    return None


def compare_visit(engine_flow, stock):
    differences = []
    differences += compare_option_files((engine_flow / "client_options.ini").read_text(), (stock / "client_options.ini").read_text())
    if (engine_flow / "keysB42.ini").read_bytes() != (stock / "client_Lua" / "keysB42.ini").read_bytes():
        differences.append("keysB42.ini differs from the stock's")
    for tab, (max_rmse, max_changed) in PICTURE_LIMITS.items():
        name = f"options_tab{tab}.png"
        numbers = picture_numbers(stock / "shots" / name, engine_flow / name)
        if numbers is None:
            differences.append(f"picture {name}: another size than the stock's")
            continue
        rmse, changed = numbers
        print(f"  tab {tab}: RMSE {rmse:.2f} percent, {changed:.3f} percent of pixels changed (limits {max_rmse}, {max_changed})")
        if rmse > max_rmse or changed > max_changed:
            differences.append(f"picture {name}: RMSE {rmse:.2f} (limit {max_rmse}), changed {changed:.3f} percent (limit {max_changed})")
    return differences


# The elements the interface draws are those that are visible with every ancestor visible. The text entry boxes of the stock are taller than ours by 5 pixels, which moves the
# elements below them in the hidden screens (the engine's text box, D35): the count of other differences is limited.
MOST_HIDDEN_LAYOUT_DIFFERENCES = 25


def visible_elements(rows):
    """The rows of a geometry list whose element and all its ancestors are visible (`depth:name(hidden)@x,y,width,height`, depth first)."""
    out, hidden_depth = [], None
    for row in rows:
        depth = int(row.split(":", 1)[0])
        if hidden_depth is not None and depth > hidden_depth:
            continue
        hidden_depth = None
        if "(hidden)" in row:
            hidden_depth = depth
            continue
        out.append(row)
    return out


def stock_resize_rows(ui_runs):
    """(rows of the layout before, after) of the newest stock run that resized its window."""
    for folder in sorted(ui_runs.glob("georesize-*"), reverse=True):
        found = {}
        for line in (folder / "mod_output.jsonl").read_text().splitlines():
            row = json.loads(line)
            if row.get("kind") == "probe" and row.get("tag") in ("menu_geometry", "resized_geometry"):
                found.setdefault(row["tag"], []).extend(row["d"]["rows"])
        if len(found) == 2:
            return found["menu_geometry"], found["resized_geometry"]
    return None


def compare_resize(report_file, ui_runs):
    stock = stock_resize_rows(ui_runs)
    if stock is None:
        return ["no stock run resized its window (probe U5_menu_geometry.lua with a pzr_u5_resize.txt)"]
    ours = {}
    for line in Path(report_file).read_text().splitlines():
        row = json.loads(line)
        ours[row["name"]] = row
    differences = []
    after = ours["resized"]
    if after["screen"] != [1920, 1080]:
        differences.append(f"resize: the screen is {after['screen']} after the resize")
    got, want = after["geometry"], stock[1]
    seen, expected = visible_elements(got), visible_elements(want)
    if len(seen) != len(expected):
        differences.append(f"resize: {len(seen)} visible elements, the stock has {len(expected)}")
    for mine, theirs in zip(seen, expected):
        if mine != theirs:
            differences.append(f"resize: visible element {mine}, the stock {theirs}")
    same_layout = lambda row: row.replace("(hidden)", "")
    others = sum(1 for mine, theirs in zip(got, want) if same_layout(mine) != same_layout(theirs)) + abs(len(got) - len(want))
    print(f"  resize: {len(seen)} visible elements equal the stock's, {others} of {len(want)} elements differ in layout (the text boxes' height)")
    if others > MOST_HIDDEN_LAYOUT_DIFFERENCES:
        differences.append(f"resize: {others} elements differ in layout from the stock's, at most {MOST_HIDDEN_LAYOUT_DIFFERENCES} allowed")
    return differences


def self_test():
    assert visible_elements(["0:A@0,0,1,1", "1:B(hidden)@0,0,1,1", "2:C@0,0,1,1", "1:D@0,0,1,1"]) == ["0:A@0,0,1,1", "1:D@0,0,1,1"]
    ours = {"O1": ("PASS", ""), "O3": ("FAIL", "x")}
    stock = {"O1": ("PASS", ""), "O3": ("PASS", "")}
    differences, _excused, _stale = compare_rules(ours, stock, {}, rules=("O1", "O3"))
    assert len(differences) == 1 and "O3" in differences[0]
    assert compare_option_files("a=1\nmpTextColor=1.0,1.0,1.0\nb=2", "a=1\nmpTextColor=0.1,0.2,0.3\nb=2") == []
    assert compare_option_files("a=1\nb=3", "a=1\nb=2")
    assert same_data({"x": 0.1}, {"x": 0.10000000149011612})
    assert read_expected(Path(__file__).with_name("expected.txt")) == {}
    print("self-test ok")
    return 0


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", type=Path)
    parser.add_argument("--expected", type=Path, default=Path(__file__).with_name("expected.txt"))
    parser.add_argument("--ui-runs", type=Path, default=UI_RUNS)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    rules_dir = args.engine / "rules" if args.engine else None
    flow_dir = args.engine / "flow" if args.engine else None
    visit = newest_stock_visit(args.ui_runs)
    if not rules_dir or not (rules_dir / "mod_output.jsonl").is_file() or not (flow_dir / "client_options.ini").is_file() or visit is None:
        print(f"BLOCKED: the engine files under {args.engine} or the stock runs under {args.ui_runs} are missing")
        return BLOCKED
    expected = read_expected(args.expected)
    stock = stock_verdicts(args.ui_runs)
    ours = run_checker(rules_dir)
    differences, excused, stale = compare_rules(ours, stock, expected)
    judged = sum(1 for rule in RULES if ours.get(rule, ("NOT-OBSERVED",))[0] != "NOT-OBSERVED")
    print(f"engine verdicts: {judged} of {len(RULES)} rules judged, {len(excused)} excused, stock visit {visit.name}")
    misc_stock = next((rows_of(f / "mod_output.jsonl", MISC_SCRIPT) for f in sorted(args.ui_runs.glob("optionsmisc-*"), reverse=True)
                       if rows_of(f / "mod_output.jsonl", MISC_SCRIPT)), {})
    if not misc_stock:
        differences.append(f"no stock run holds the rows of {MISC_SCRIPT}")
    differences += compare_misc(rows_of(rules_dir / "mod_output.jsonl", MISC_SCRIPT), misc_stock)
    differences += compare_visit(flow_dir, visit)
    differences += compare_resize(args.engine / "resize" / "report.jsonl", args.ui_runs)
    for line in differences[:40]:
        print("  " + line)
    for rule in sorted(excused):
        print(f"  EXCUSED {rule} {expected[rule]}")
    for rule in stale:
        print(f"  stale expected entry (the engine judges it as the stock does): {rule}")
    print(f"result: {len(differences)} differences")
    return 1 if differences or stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
