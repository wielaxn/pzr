#!/usr/bin/env python3
"""Compares the client's game states and solo start with the recorded runs of the stock client (harness ui_flow; interface step U6).

    python3 tools/parity/ui_flow/compare.py --engine DIR [--ui-runs DIR]
    python3 tools/parity/ui_flow/compare.py --self-test

DIR holds what the three probes of `scenario.toml` wrote: `flow/` (`trace.jsonl`, `evals.jsonl` with the Lua's state rows, the pictures), `cache/` (the cache folder of the run), `background/` (the title screen's pictures) and `modes/` (the game modes' probe rows). The stock
side is the newest recorded run of each kind under `.local/ui`. Rows, each `PASS`, `FAIL` or `SKIP` (a recording missing):

 F1  the events of the start come in the stock's order: ours, taken as first firings up to `OnLoad`, are a subsequence of the stock's first firings of a new solo
     game; the events of the stock that ours does not fire are listed (they belong to the world and the player, deviation D245);
 F2  every menu frame fires OnFETick, OnPreUIDraw, OnPostUIDraw and OnRenderTick once each in this order and no OnTick (B6 measured);
 F3  the queue screen lasts one frame and fires nothing; the loading screen fires no frame event (B7, B23);
 F4  OnCreateUI, then OnGameStart and OnLoad back to back, all after OnSave (B16, B17 settled);
 F5  every game frame fires OnTickEvenPaused, OnTick, OnPostRender, OnPreUIDraw, OnPostUIDraw, OnRenderTick in this order; a paused frame has no OnTick (B21, B22);
 F6  the Lua's state at the menu, in the game, paused and back at the menu, as the stock measured (mode, speed, paused, latest save, world name's shape);
 F7  the files of the start: `latestSave.ini` of two lines (the world's name and the mode) and the world's folder below `Saves/<mode>/`;
 F8  after the exit the Lua world is new: `OnGameBoot` first and `OnMainMenuEnter` after it (B25);
 F9  the game modes: the constants, titles, descriptions, thumbnails and videos of the registry equal the stock's;
 F10 the loading screen's intro texts sit where the stock's do: the rows and columns the text covers, at its full brightness;
 F11 the title screen's still picture equals the stock's (right of the menu, RMSE), and its flash rises to the stock's peak brightness and falls back.

Exit status 0: no difference; 1: differences; 3: engine files or stock runs missing (blocked). Python 3.11+, standard library plus Pillow and numpy.
"""
import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
BLOCKED = 3
UI_RUNS = ROOT / ".local" / "ui"
FRAME_MENU_EVENTS = ["OnFETick", "OnPreUIDraw", "OnPostUIDraw", "OnRenderTick"]
FRAME_GAME_EVENTS = ["OnTickEvenPaused", "OnTick", "OnPostRender", "OnPreUIDraw", "OnPostUIDraw", "OnRenderTick"]
EVENTS_OF_THE_START = {"OnSpawnRegionsLoaded", "OnPreMapLoad"}
WORLD_NAME_SHAPE = re.compile(r"^\d{4}-\d\d-\d\d_\d\d-\d\d-\d\d$")
# The picture rows: the stock's intro texts at their hold times (loading_006, loading_012, loading_020: left, top, right, bottom of the text's pixels) and the
# columns right of the menu where the title picture is compared.
INTRO_HOLD_SHOTS = {"intro1": "loading_006", "intro2": "loading_012", "intro3": "loading_020"}
BBOX_TOLERANCE_PX = 2
TEXT_THRESHOLD = 12
PICTURE_FROM_COLUMN = 450
STILL_RMSE_LIMIT = 16.0
FLASH_PEAK_TOLERANCE = 0.03
FLASH_REST_TOLERANCE = 0.005
STOCK_STILL = "t10.png"
STOCK_PEAK = "t23.png"


def newest(pattern: str, uses: str | None = None, root: Path = UI_RUNS) -> Path | None:
    """The newest run folder under `root` that matches `pattern` (and holds the file `uses`)."""
    found = sorted(p for p in root.glob(pattern) if uses is None or (p / uses).exists())
    return found[-1] if found else None


def read_rows(path: Path) -> list[dict]:
    return [json.loads(line) for line in path.read_text().splitlines() if line.strip()]


def first_firings(rows: list[dict]) -> list[str]:
    """The distinct event names of a trace in the order they first fired, up to and including OnLoad."""
    seen: list[str] = []
    for row in rows:
        if row["screen"] == "Reset":
            break
        for name in row["events"]:
            if name not in seen:
                seen.append(name)
            if name == "OnLoad":
                return seen
    return seen


def stock_first_firings(run: Path) -> list[str]:
    """The longest `evseq` row of a stock census run: its events in the order of their first firing."""
    best: list[str] = []
    for row in read_rows(run / "mod_output.jsonl"):
        if row.get("kind") == "evseq":
            names = [entry[0] for entry in row["seq"]]
            if len(names) > len(best):
                best = names
    return best


def is_subsequence(ours: list[str], theirs: list[str]) -> list[str]:
    """The events of `ours` that cannot be found in `theirs` in order (empty: a subsequence)."""
    position = 0
    lost = []
    for name in ours:
        try:
            position = theirs.index(name, position) + 1
        except ValueError:
            lost.append(name)
    return lost


def check_event_order(rows, stock_run) -> tuple[list[str], list[str]]:
    theirs = stock_first_firings(stock_run)
    # the stock's record holds the events of the start and the world, not the per-frame and input events: only the names it knows are compared
    ours = [name for name in first_firings(rows) if name in theirs]
    lost = is_subsequence(ours, theirs)
    missing = [name for name in theirs[: theirs.index("OnLoad") + 1 if "OnLoad" in theirs else len(theirs)] if name not in ours]
    return ([f"F1 {name}: fired out of the stock's order or never by the stock" for name in lost], missing)


def by_screen(rows, screen):
    return [row for row in rows if row["screen"] == screen]


def check_menu_frames(rows) -> list[str]:
    frames = [row for row in by_screen(rows, "MainMenu") if "OnFETick" in row["events"] or "OnPreUIDraw" in row["events"]]
    wrong = [row["f"] for row in frames if [e for e in row["events"] if e in FRAME_MENU_EVENTS] != FRAME_MENU_EVENTS or "OnTick" in row["events"]]
    return [f"F2 {len(wrong)} of {len(frames)} menu frames differ (first: frame {wrong[0]})"] if wrong else []


def check_loading(rows) -> list[str]:
    out = []
    queue = by_screen(rows, "LoadingQueue")
    if len(queue) != 1 or queue[0]["events"]:
        out.append(f"F3 the queue screen ran {len(queue)} frames and fired {sum(len(r['events']) for r in queue)} events")
    forbidden = set(FRAME_MENU_EVENTS + ["OnTick", "OnTickEvenPaused", "OnPostRender"])
    loud = [row["f"] for row in by_screen(rows, "GameLoading") if forbidden & set(row["events"])]
    if loud:
        out.append(f"F3 the loading screen fired frame events in {len(loud)} frames (first: {loud[0]})")
    return out


def check_start_events(rows) -> list[str]:
    names = [name for row in rows for name in row["events"]]
    try:
        save, ui, start, load = (names.index(n) for n in ("OnSave", "OnCreateUI", "OnGameStart", "OnLoad"))
    except ValueError as why:
        return [f"F4 an event of the start is missing: {why}"]
    return [] if save < ui < start and load == start + 1 else [f"F4 order OnSave {save}, OnCreateUI {ui}, OnGameStart {start}, OnLoad {load}"]


def check_game_frames(rows) -> list[str]:
    out = []
    game = by_screen(rows, "InGame")
    # the frame that enters the game runs no game update: the first one comes on the next pass (B17)
    frames = [row for row in game if "OnPreUIDraw" in row["events"] and "OnLoad" not in row["events"]]
    for row in frames:
        seen = [e for e in row["events"] if e in FRAME_GAME_EVENTS]
        expected = [e for e in FRAME_GAME_EVENTS if e != "OnTick" or "OnTick" in seen]
        if seen != expected:
            out.append(f"F5 frame {row['f']}: {seen}")
            break
    paused = [row for row in frames if "OnTick" not in row["events"] and "OnTickEvenPaused" in row["events"]]
    if not paused:
        out.append("F5 no paused frame was seen")
    return out


def read_states(evals: Path) -> dict[str, list[str]]:
    """The Lua's state rows of the script (`eval` actions): `ingame;speed;paused;mode;world;latest save`."""
    return {row["name"]: row["text"].split(";") for row in read_rows(evals)}


def check_states(states) -> list[str]:
    out = []
    expect = {"menu": ("false", "0", "false", "Sandbox"), "game": ("true", "1", "false", "Apocalypse"),
              "paused": ("true", "0", "true", "Apocalypse"), "menu2": ("false", "0", "false", "Sandbox")}
    for name, want in expect.items():
        got = states.get(name)
        if got is None:
            out.append(f"F6 no state row {name}")
        elif tuple(got[:4]) != want:
            out.append(f"F6 {name}: {got[:4]} instead of {list(want)}")
    game = states.get("game", [])
    if len(game) >= 6:
        world, latest = game[4], game[5]
        if not WORLD_NAME_SHAPE.match(world) or latest != f"{world}|Apocalypse":
            out.append(f"F6 world {world!r} latest {latest!r}")
    return out


def check_files(cache: Path) -> list[str]:
    latest = cache / "latestSave.ini"
    if not latest.exists():
        return ["F7 latestSave.ini was not written"]
    lines = latest.read_text().splitlines()
    out = [] if len(lines) == 2 and WORLD_NAME_SHAPE.match(lines[0]) and lines[1] == "Apocalypse" else [f"F7 latestSave.ini holds {lines}"]
    if len(lines) == 2 and not (cache / "Saves" / lines[1] / lines[0]).is_dir():
        out.append("F7 the world's folder is missing")
    return out


def check_reset(rows) -> list[str]:
    reset = [row for row in rows if row["screen"] == "Reset"]
    if not reset:
        return ["F8 no reset after the exit"]
    events = reset[0]["events"]
    ok = events[:1] == ["OnGameBoot"] and "OnMainMenuEnter" in events and events.index("OnGameBoot") < events.index("OnMainMenuEnter")
    return [] if ok else [f"F8 the new Lua world fired {events}"]


def game_mode_rows(path: Path) -> dict[str, list]:
    rows: dict[str, list] = {}
    for row in read_rows(path):
        if row.get("tag") in ("gamemode", "gamemode_keys", "core_mode"):
            rows.setdefault(row["tag"], []).append(row["d"])
    return rows


def check_game_modes(ours: Path, stock_run: Path) -> list[str]:
    theirs = game_mode_rows(stock_run / "mod_output.jsonl")
    mine = game_mode_rows(ours / "mod_output.jsonl")
    return [f"F9 {tag}: {len(mine.get(tag, []))} rows against the stock's {len(theirs[tag])}" for tag in theirs if mine.get(tag) != theirs[tag]]


# the rows where an intro text can be (the loading text sits near the bottom and is not part of this row)
INTRO_ROWS = (200, 520)


def text_box(path: Path):
    import numpy as np
    from PIL import Image
    pixels = np.asarray(Image.open(path).convert("L"), dtype=int)[INTRO_ROWS[0]:INTRO_ROWS[1]]
    rows, cols = np.where(pixels > TEXT_THRESHOLD)
    top = INTRO_ROWS[0]
    return None if len(rows) == 0 else (int(cols.min()), int(rows.min()) + top, int(cols.max()), int(rows.max()) + top, int(pixels.max()))


def check_intro_pictures(flow: Path, stock_run: Path) -> list[str]:
    out = []
    for ours_name, stock_name in INTRO_HOLD_SHOTS.items():
        ours = text_box(flow / f"{ours_name}.png")
        theirs = text_box(stock_run / "shots" / f"{stock_name}.png")
        # the text sits in the middle rows only: the stock's picture holds the bottom text too at the first shot
        if ours is None or theirs is None:
            out.append(f"F10 {ours_name}: no text found")
            continue
        if any(abs(a - b) > BBOX_TOLERANCE_PX for a, b in zip(ours[:4], theirs[:4])) or ours[4] != theirs[4]:
            out.append(f"F10 {ours_name}: text box {ours} against the stock's {theirs}")
    return out


def mean_brightness(path: Path) -> float:
    """The mean brightness (0 to 1) of the columns right of the menu."""
    import numpy as np
    from PIL import Image
    return float(np.asarray(Image.open(path).convert("L"), dtype=float)[:, PICTURE_FROM_COLUMN:].mean() / 255)


def check_title(background: Path, stock_run: Path) -> list[str]:
    import numpy as np
    from PIL import Image
    out = []
    ours = np.asarray(Image.open(background / "menu_still.png").convert("RGB"), dtype=float)
    theirs = np.asarray(Image.open(stock_run / "shots" / STOCK_STILL).convert("RGB"), dtype=float)
    rmse = float(np.sqrt(((ours - theirs)[:, PICTURE_FROM_COLUMN:] ** 2).mean()))
    if rmse > STILL_RMSE_LIMIT:
        out.append(f"F11 the still picture differs from the stock's: RMSE {rmse:.1f} over {STILL_RMSE_LIMIT}")
    peak, stock_peak = mean_brightness(background / "menu_flash_peak.png"), mean_brightness(stock_run / "shots" / STOCK_PEAK)
    rest, stock_rest = mean_brightness(background / "menu_after_flash.png"), mean_brightness(stock_run / "shots" / STOCK_STILL)
    if abs(peak - stock_peak) > FLASH_PEAK_TOLERANCE:
        out.append(f"F11 flash peak: the flash peaks at mean brightness {peak:.4f}, the stock's at {stock_peak:.4f}")
    if abs(rest - stock_rest) > FLASH_REST_TOLERANCE:
        out.append(f"F11 flash rest: after the flash the mean brightness is {rest:.4f}, the stock's at rest {stock_rest:.4f}")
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


def self_test() -> int:
    rows = [
        {"f": 1, "screen": "MainMenu", "events": ["OnFETick", "OnPreUIDraw", "OnPostUIDraw", "OnRenderTick"]},
        {"f": 2, "screen": "LoadingQueue", "events": []},
        {"f": 3, "screen": "GameLoading", "events": ["OnPreMapLoad", "OnSave"]},
        {"f": 4, "screen": "InGame", "events": ["OnCreateUI", "OnGameStart", "OnLoad", "OnPostRender", "OnPreUIDraw", "OnPostUIDraw", "OnRenderTick"]},
        {"f": 5, "screen": "InGame", "events": ["OnTickEvenPaused", "OnTick", "OnPostRender", "OnPreUIDraw", "OnPostUIDraw", "OnRenderTick"]},
        {"f": 6, "screen": "InGame", "events": ["OnTickEvenPaused", "OnPostRender", "OnPreUIDraw", "OnPostUIDraw", "OnRenderTick"]},
        {"f": 7, "screen": "Reset", "events": ["OnGameBoot", "OnMainMenuEnter"]},
    ]
    assert not check_menu_frames(rows) and not check_loading(rows) and not check_start_events(rows) and not check_game_frames(rows) and not check_reset(rows)
    assert is_subsequence(["a", "c"], ["a", "b", "c"]) == [] and is_subsequence(["c", "a"], ["a", "b", "c"]) == ["a"]
    assert check_states({"menu": ["false", "0", "false", "Sandbox"]})
    assert read_expected(Path(__file__).with_name("expected.txt")) is not None
    print("self-test ok")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--engine", type=Path)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--ui-runs", type=Path, default=UI_RUNS)
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    runs = args.ui_runs
    census = newest("s5-census-*", "mod_output.jsonl", runs)
    modes_run = newest("u6-gamemodes-*", "mod_output.jsonl", runs)
    flow_run = newest("u6-flow-*", "shots/loading_020.png", runs)
    still_run = newest("lightning-novideo-*", "shots/t23.png", runs)
    needed = {"engine trace": args.engine and (args.engine / "flow" / "trace.jsonl").exists(), "s5-census": census, "u6-gamemodes": modes_run, "u6-flow": flow_run, "lightning-novideo": still_run}
    missing = [name for name, found in needed.items() if not found]
    if missing:
        print("BLOCKED: missing " + ", ".join(missing))
        return BLOCKED
    rows = read_rows(args.engine / "flow" / "trace.jsonl")
    differences, notes = [], []
    lost, absent = check_event_order(rows, census)
    differences += lost
    notes.append(f"F1 events of the stock's start that the engine does not fire ({len(absent)}): {', '.join(absent)}")
    differences += check_menu_frames(rows) + check_loading(rows) + check_start_events(rows) + check_game_frames(rows) + check_reset(rows)
    differences += check_states(read_states(args.engine / "flow" / "evals.jsonl"))
    differences += check_files(args.engine / "cache")
    differences += check_game_modes(args.engine / "modes", modes_run)
    differences += check_intro_pictures(args.engine / "flow", flow_run)
    differences += check_title(args.engine / "background", still_run)
    excused = read_expected(Path(__file__).with_name("expected.txt"))
    real = [d for d in differences if not any(d.startswith(row) for row in excused)]
    stale = [row for row in excused if not any(d.startswith(row) for d in differences)]
    for note in notes:
        print(f"NOTE {note}")
    for difference in differences:
        mark = "EXCUSED" if difference not in real else "FAIL"
        print(f"{mark} {difference}" + (f"  ({excused[next(r for r in excused if difference.startswith(r))]})" if mark == "EXCUSED" else ""))
    for row in stale:
        print(f"FAIL stale entry of expected.txt: {row} no longer differs")
    print(f"{len(real)} differences, {len(differences) - len(real)} excused")
    return 1 if real or stale else 0


if __name__ == "__main__":
    sys.exit(main())
