#!/usr/bin/env python3
"""Compares the scroll bars of the client's lists with the stock client's (harness ui_scroll; the scroll bars and list boxes of the shipped Lua over our input and drawing).

    python3 tools/parity/ui_scroll/compare.py --engine DIR [--ui-runs DIR]
    python3 tools/parity/ui_scroll/compare.py --self-test

DIR holds what the two probes of `scenario.toml` wrote: `rows/mod_output.jsonl` (the probe `tests/oracle/ui/probes/C_scrollbars.lua` on the client role of the Lua host with its input devices:
the state of every visible scroll bar after each step) and `pictures/*.png` (the same steps played through the window's input, `scroll_flow.jsonl`). The stock side is the newest run of
that probe under `.local/ui` (`scrollbars-*`; the probe drives the stock client with real pointer and wheel input). The list is the occupation screen's list of 49 rows in a box of 253 pixels;
the steps: three wheel notches down and one up, a press on the thumb, four drags of 10 pixels, the release, three clicks on the lower arrow area, two on the upper one, a click on the track
below the thumb and one above it. Rows, each `FAIL` when it differs:

 SB1  after each wheel notch: the list's scroll offset (to 0.5 pixel), the bar's position (to 0.005) and the thumb's top (to 1 pixel) equal the stock's;
 SB2  press, four drags and release on the thumb: the same, and the bar is `scrolling` from the press to the release;
 SB3  the clicks on the arrow areas: the same;
 SB4  the clicks on the track: the same;
 SB5  the drawn thumb: its top and bottom rows in the picture (at the thumb's column) are where the Lua says the thumb is (`bary`, `barheight`, to 1 pixel) and where the stock's picture has them;
 SB6  the arrow areas at the two ends of the bar are drawn as in the stock (root mean square of the glyph rows, 2 to 13, at each end, 10 grey levels at most);
 SB7  the scroll bars of the spawn selection screen have the stock's place, size and thumb size (the screen's left column and the map beside it are not built yet: `expected.txt`).

Exit status 0: no difference; 1: differences; 3: engine files or the stock run missing (blocked). Python 3.11+, standard library plus Pillow and numpy.
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
BLOCKED = 3
UI_RUNS = ROOT / ".local" / "ui"
OFFSET_TOLERANCE = 0.5
POSITION_TOLERANCE = 0.005
THUMB_TOP_TOLERANCE = 1
THUMB_EDGE_TOLERANCE = 1
# An arrow pressed in the step before is still settling when the picture is taken (the frames of the two clients are not in step), so the limit is not tight.
ARROW_RMSE_LIMIT = 10.0
ARROW_ROWS = 16
# The rows of an arrow area the arrow glyph covers, counted from the end of the bar (the rows at the very ends belong to the list's own border lines).
GLYPH_FROM, GLYPH_TO = 2, 14
# The list under test: the occupation screen's list whose box starts at this window position, and the column the thumb is looked for in.
LIST_X, LIST_Y = 433, 96
THUMB_COLUMN_OFFSET = 9
THUMB_BRIGHTNESS = 30
STEPS = {
    "SB1": ["wheel_down1", "wheel_down2", "wheel_down3", "wheel_up1"],
    "SB2": ["thumb_press", "thumb_drag1", "thumb_drag2", "thumb_drag3", "thumb_drag4", "thumb_release"],
    "SB3": ["arrow_down1", "arrow_down2", "arrow_down3", "arrow_up1", "arrow_up2"],
    "SB4": ["track_below", "track_above"],
}
# The pictures taken with the pointer on the bar itself (the pointer over the list's rows adds a tooltip over the bar).
BAR_PICTURES = STEPS["SB2"] + STEPS["SB3"] + STEPS["SB4"]


def read_rows(path: Path) -> list[dict]:
    return [json.loads(line) for line in path.read_text().splitlines() if line.strip()]


def newest_stock(runs: Path) -> Path | None:
    for run in sorted(runs.glob("scrollbars-*"), reverse=True):
        path = run / "mod_output.jsonl"
        if path.exists() and (run / "shots" / "track_above.png").exists() and '"scroll_y"' in path.read_text():
            return run
    return None


def list_bars(path: Path) -> dict[str, dict]:
    """The bar of the list under test after each step, by step name."""
    found = {}
    for row in read_rows(path):
        if row.get("kind") != "probe" or "bars" not in row.get("d", {}):
            continue
        for bar in row["d"]["bars"]:
            if abs(bar["parent_x"] - LIST_X) < 2 and bar["parent_y"] == LIST_Y and bar["parent_type"].endswith("ListBox"):
                found[row["tag"]] = bar
    return found


def spawn_bars(path: Path) -> list[dict]:
    for row in read_rows(path):
        if row.get("kind") == "probe" and row.get("tag") == "spawn_list":
            return sorted(row["d"]["bars"], key=lambda bar: (bar["y"], bar["x"]))
    return []


def thumb_top(bar: dict) -> float:
    return bar["bar"]["bary"]


def compare_state(row: str, step: str, stock: dict, ours: dict) -> list[str]:
    out = []
    name = f"{row} {step}"
    if abs(stock["scroll_y"] - ours["scroll_y"]) > OFFSET_TOLERANCE:
        out.append(f"{name}: the list is scrolled to {ours['scroll_y']:.2f}, the stock's {stock['scroll_y']:.2f}")
    if abs(stock["bar"]["pos"] - ours["bar"]["pos"]) > POSITION_TOLERANCE:
        out.append(f"{name}: the bar's position is {ours['bar']['pos']:.4f}, the stock's {stock['bar']['pos']:.4f}")
    if abs(thumb_top(stock) - thumb_top(ours)) > THUMB_TOP_TOLERANCE:
        out.append(f"{name}: the thumb's top is {thumb_top(ours)}, the stock's {thumb_top(stock)}")
    if row == "SB2" and stock["bar"]["scrolling"] != ours["bar"]["scrolling"]:
        out.append(f"{name}: scrolling is {ours['bar']['scrolling']}, the stock's {stock['bar']['scrolling']}")
    return out


def check_rows(stock: dict[str, dict], ours: dict[str, dict]) -> list[str]:
    out = []
    for row, steps in STEPS.items():
        for step in steps:
            if step not in stock:
                continue
            if step not in ours:
                out.append(f"{row} {step}: the engine run has no row")
                continue
            out += compare_state(row, step, stock[step], ours[step])
    return out


def thumb_extent(picture, bar: dict) -> tuple[int, int] | None:
    """The first and last row (from the bar's top) that are brighter than the track, between the two arrow areas, at the thumb's column."""
    import numpy as np
    from PIL import Image
    pixels = np.asarray(Image.open(picture).convert("RGB")).astype(int)
    column = bar["x"] + THUMB_COLUMN_OFFSET
    rows = pixels[bar["y"] + ARROW_ROWS : bar["y"] + bar["h"] - ARROW_ROWS, column, :].mean(axis=1)
    lit = [i + ARROW_ROWS for i, value in enumerate(rows) if value > THUMB_BRIGHTNESS]
    return (lit[0], lit[-1]) if lit else None


def check_thumb_pictures(stock_run: Path, stock: dict[str, dict], pictures: Path, ours: dict[str, dict]) -> list[str]:
    out = []
    for step in BAR_PICTURES:
        if step not in stock or step not in ours or not (pictures / f"{step}.png").exists():
            out.append(f"SB5 {step}: a picture or a row is missing")
            continue
        theirs = thumb_extent(stock_run / "shots" / f"{step}.png", stock[step])
        mine = thumb_extent(pictures / f"{step}.png", ours[step])
        if theirs is None or mine is None:
            out.append(f"SB5 {step}: no thumb found in the picture (stock {theirs}, engine {mine})")
            continue
        wanted = (ours[step]["bar"]["bary"], ours[step]["bar"]["bary"] + ours[step]["bar"]["barheight"] - 1)
        if max(abs(mine[0] - wanted[0]), abs(mine[1] - wanted[1])) > THUMB_EDGE_TOLERANCE:
            out.append(f"SB5 {step}: the thumb is drawn at rows {mine}, the Lua puts it at {wanted}")
        if max(abs(mine[0] - theirs[0]), abs(mine[1] - theirs[1])) > THUMB_EDGE_TOLERANCE:
            out.append(f"SB5 {step}: the thumb is drawn at rows {mine}, the stock's picture has it at {theirs}")
    return out


def arrow_rmse(stock_picture, our_picture, bar: dict) -> float:
    import numpy as np
    from PIL import Image
    box = (bar["x"], bar["y"], bar["x"] + bar["w"], bar["y"] + bar["h"])
    a = np.asarray(Image.open(stock_picture).convert("RGB").crop(box)).astype(float)
    b = np.asarray(Image.open(our_picture).convert("RGB").crop(box)).astype(float)
    ends = np.r_[GLYPH_FROM:GLYPH_TO, bar["h"] - GLYPH_TO : bar["h"] - GLYPH_FROM]
    return float(np.sqrt(((a[ends] - b[ends]) ** 2).mean()))


def check_arrow_pictures(stock_run: Path, stock: dict[str, dict], pictures: Path) -> list[str]:
    out = []
    for step in BAR_PICTURES:
        if step in stock and (pictures / f"{step}.png").exists():
            rmse = arrow_rmse(stock_run / "shots" / f"{step}.png", pictures / f"{step}.png", stock[step])
            if rmse > ARROW_RMSE_LIMIT:
                out.append(f"SB6 {step}: the arrow areas differ from the stock's picture (rmse {rmse:.1f}, limit {ARROW_RMSE_LIMIT})")
    return out


def check_spawn_screen(stock_path: Path, our_path: Path) -> list[str]:
    stock, ours = spawn_bars(stock_path), spawn_bars(our_path)
    if len(stock) != len(ours):
        return [f"SB7 spawn screen: {len(ours)} scroll bars, the stock's {len(stock)}"]
    out = []
    for theirs, mine in zip(stock, ours):
        place = lambda b: (b["x"], b["y"], b["w"], b["h"], b["bar"].get("barheight"))
        if place(theirs) != place(mine):
            out.append(f"SB7 spawn screen {theirs['parent_type']}: the bar is at {place(mine)} (x, y, width, height, thumb height), the stock's {place(theirs)}")
    return out


def read_expected(path: Path) -> dict[str, str]:
    """The rows the harness cannot judge yet: `ROW reason` per line (`#` starts a comment)."""
    rows = {}
    for line in path.read_text().splitlines():
        line = line.split("#", 1)[0].strip()
        if line:
            row, _, reason = line.partition(" ")
            rows[row.strip()] = reason.strip()
    return rows


def judge(differences: list[str], excused: dict[str, str]) -> int:
    real = [d for d in differences if not any(d.startswith(row) for row in excused)]
    stale = [row for row in excused if not any(d.startswith(row) for d in differences)]
    for difference in differences:
        if difference in real:
            print(f"FAIL {difference}")
        else:
            print(f"EXCUSED {difference}  ({excused[next(r for r in excused if difference.startswith(r))]})")
    for row in stale:
        print(f"FAIL stale entry of expected.txt: {row} no longer differs")
    print(f"{len(real)} differences, {len(differences) - len(real)} excused")
    return 1 if real or stale else 0


def self_test() -> int:
    def bar(scroll_y, pos, bary, scrolling=False):
        return {"scroll_y": scroll_y, "bar": {"pos": pos, "bary": bary, "scrolling": scrolling}}
    same = check_rows({"wheel_down1": bar(-22, 0.027, 21)}, {"wheel_down1": bar(-22, 0.027, 21)})
    off = check_rows({"wheel_down1": bar(-22, 0.027, 21)}, {"wheel_down1": bar(0, 0, 16)})
    dead = check_rows({"thumb_press": bar(-44, 0.05, 26, True)}, {"thumb_press": bar(-44, 0.05, 26, False)})
    ok = not same and len(off) == 3 and len(dead) == 1
    ok = ok and judge(["SB7 x"], {"SB7": "r"}) == 0 and judge(["SB1 x"], {"SB7": "r"}) == 1
    print("self-test " + ("ok" if ok else "FAILED"))
    return 0 if ok else 1


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--engine", type=Path)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--ui-runs", type=Path, default=UI_RUNS)
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    stock_run = newest_stock(args.ui_runs)
    rows_file = args.engine / "rows" / "mod_output.jsonl" if args.engine else None
    pictures = args.engine / "pictures" if args.engine else None
    needed = {"engine rows": rows_file and rows_file.exists(), "engine pictures": pictures and (pictures / "track_above.png").exists(), "stock scrollbars run": stock_run}
    missing = [name for name, found in needed.items() if not found]
    if missing:
        print("BLOCKED: missing " + ", ".join(missing))
        return BLOCKED
    stock, ours = list_bars(stock_run / "mod_output.jsonl"), list_bars(rows_file)
    differences = check_rows(stock, ours)
    differences += check_thumb_pictures(stock_run, stock, pictures, ours)
    differences += check_arrow_pictures(stock_run, stock, pictures)
    differences += check_spawn_screen(stock_run / "mod_output.jsonl", rows_file)
    print(f"NOTE stock run {stock_run.name}: {len(stock)} steps, engine {len(ours)} steps")
    return judge(differences, read_expected(Path(__file__).with_name("expected.txt")))


if __name__ == "__main__":
    sys.exit(main())
