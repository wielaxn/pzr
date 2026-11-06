#!/usr/bin/env python3
"""Records the goldens of the navigation cases (spec writer, our own code): starts the persistent scratch server of navrun.py behind the resource
guard, runs every case file of tests/sim/cases/navigation/ through navq.py (moving the bot to the right part of the map for the map files) and
copies the answers to .local/golden/zombies/NAV2_<file>-<run id>/lines.jsonl, where tests/oracle/sim/check_paths.py reads them.
    python3 tests/oracle/zombies/navgolden.py [--attach] [FILE_STEM ...]    (all files when none is named; --attach uses a server already running)"""
import json
import os
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "tools"))
import regen_tables  # noqa: E402  (the navigation case files are generated, not committed)
CASES = ROOT / "tests" / "sim" / "cases" / "navigation"
GOLD = ROOT / ".local" / "golden" / "zombies"
QUEUE = ROOT / ".local" / "nav" / "queue"
RESULTS = ROOT / ".local" / "nav" / "results"
FIELD = (10628.5, 9278.5)          # the open field where arenas of 14 squares fit
SPAWN = (10640.5, 9400.5)
BOT_AT = {"map_openings": SPAWN, "map_levels": (10870.5, 9780.5), "map_distance": (10896.5, 10050.5),
          "arena_window_hook": (10628.5, 9416.5), "arena_window_pocket": (10592.5, 9406.5), "arena_stairs": (10628.5, 9416.5), "arena_tie_hook": SPAWN, "arena_stairs_flights": SPAWN, "arena_chunk_scan": SPAWN}   # the two window files name absolute squares (origin in the case)
WAIT = {"arena_tie_hook": 1500, "arena_chunk_scan": 3000, "arena_stairs": 1500, "arena_ties": 1500, "arena_diag_pieces": 1200, "arena_vehicle_hulls": 1500, "arena_cost_series": 2400, "arena_animals": 2400, "arena_window_hook": 2400, "arena_window_pocket": 3000, "arena_random": 900, "arena_los_wall": 2400, "arena_los_square": 1200, "arena_corner": 900, "arena_lines": 1500, "arena_loops": 1200}


def start_server():
    QUEUE.mkdir(parents=True, exist_ok=True)
    for f in QUEUE.glob("*"):
        f.unlink()
    log = open(ROOT / ".local" / "nav" / "serve.log", "w")
    subprocess.Popen([sys.executable, str(ROOT / "tools" / "oracle" / "resource_guard.py"), "run", "--role", "nav", "--label", "navgolden", "--",
                      sys.executable, str(HERE / "navrun.py"), "serve", "--debug"], stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    while "serving" not in (ROOT / ".local" / "nav" / "serve.log").read_text():
        time.sleep(5)


def move_bot(name, xy):
    mv = QUEUE / f"{name}.move"
    mv.write_text(f"{xy[0]} {xy[1]}\n")
    while not mv.with_suffix(".mout").exists():
        time.sleep(1)


def main():
    if not regen_tables.ensure_present(ROOT):
        raise SystemExit("the navigation case files are generated and some are missing: make them with python3 tools/regen_tables.py")
    args = [a for a in sys.argv[1:] if a != "--attach"]
    attach = "--attach" in sys.argv[1:]            # use the server of `navrun.py serve` that is already running (it is left running)
    stems = args or sorted(p.stem for p in CASES.glob("*.jsonl") if not p.stem.startswith("_"))
    if not attach:
        start_server()
    run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    where = None
    for stem in stems:
        want = BOT_AT.get(stem, FIELD)
        if want != where:
            move_bot(f"mv-{stem}", want)
            where = want
        r = subprocess.run([sys.executable, str(HERE / "navq.py"), "cases", stem, str(CASES / f"{stem}.jsonl"), "--show", "0", "--wait", str(WAIT.get(stem, 600))],
                           capture_output=True, text=True)
        out = GOLD / f"NAV2_{stem}-{run_id}"
        out.mkdir(parents=True, exist_ok=True)
        lines = (RESULTS / f"{stem}.jsonl").read_text().splitlines()
        (out / "lines.jsonl").write_text("\n".join(lines) + "\n")
        (out / "meta.json").write_text(json.dumps({"run": run_id, "file": stem, "lines": len(lines), "navq_rc": r.returncode, "bot": want}) + "\n")
        print(stem, len(lines), "lines", flush=True)
    if not attach:
        (QUEUE / "STOP").write_text("")


if __name__ == "__main__":
    main()
