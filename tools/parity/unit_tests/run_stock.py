#!/usr/bin/env python3
"""Stock side of the unit-test suite (task UNIT-TESTS): runs the shipped Debug Menu's Unit Tests window in the stock client and records, for every test, the status the window shows.

    python3 tools/parity/unit_tests/run_stock.py [--mode single|all|both] [--only a,b] [--timeout S] [--out DIR]

The stock client starts in debug mode (`-debug`), silenced (silent_audio_env, private runtime folder, `pactl` watch), on the copy in .local/oracle-install with a scratch profile, behind the resource
guard and the client lock (`tools/oracle/ui_oracle.py`; never Steam). The shared Lua body plays the creation screens, stands the player on the open field, opens the Debug Menu,
presses its Unit Tests button and then every Run button (mode single), or Run All Tests (all), and writes one row per test. Output (gitignored): `.local/golden/unit_tests/<run-id>/`
(results.json, mod_output.jsonl, client.log, shots/) and `.local/golden/unit_tests/latest.json` (a pointer).
Exit status 0: the run reached its end row; 2: it did not (the reason is in results.json "blocked"); 75: the guard refused to start (memory or slots).
"""
import argparse
import json
import shutil
import subprocess
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import results as rs  # noqa: E402

ROOT = Path(__file__).resolve().parents[3]
BODY_DIR = ROOT / "tests" / "oracle" / "ui" / "unit_tests"
UI_RESULTS = ROOT / ".local" / "ui"
GOLDEN = ROOT / ".local" / "golden" / "unit_tests"
LOCK_WAIT_S = 1800


def description(args):
    parts = [f'mode = "{args.mode}"', f"test_timeout_s = {args.test_timeout}", f"idle_hang_s = {args.idle_hang}", "shim = " + ("true" if args.shim else "false"), "console = " + ("false" if args.no_console else "true")]
    if args.only:
        parts.append("only = {" + ", ".join(f'"{n}"' for n in args.only.split(",")) + "}")
    return "return { " + ", ".join(parts) + " }\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--mode", default="single", choices=["single", "all", "both"])
    ap.add_argument("--only", default="")
    ap.add_argument("--test-timeout", type=int, default=150, help="seconds a test may run before the harness stops it and records a hang")
    ap.add_argument("--seconds", type=int, default=7200, help="seconds the whole script may run after the menu is reached")
    ap.add_argument("--idle-hang", type=int, default=10, help="seconds the window may wait for a test whose action queue is empty before the harness records a hang")
    ap.add_argument("--shim", action="store_true", help="define the names the shipped window needs and the engine lacks (listed in the `shims` row), to see what fails behind them")
    ap.add_argument("--no-console", action="store_true", help="skip the five console tests (MapObjectTest*, RecipeTest*)")
    ap.add_argument("--lock-wait", type=int, default=LOCK_WAIT_S)
    ap.add_argument("--label", default="unit_tests")
    ap.add_argument("--out", type=Path, default=None)
    args = ap.parse_args()

    work = Path(tempfile.mkdtemp(prefix="unit-tests-"))
    desc = work / "ut_desc.lua"
    desc.write_text(description(args))
    before = set(UI_RESULTS.glob(f"{args.label}-*")) if UI_RESULTS.exists() else set()
    cmd = [sys.executable, str(ROOT / "tools" / "oracle" / "resource_guard.py"), "run", "--role", "ui", "--label", args.label, "--",
           sys.executable, str(ROOT / "tools" / "oracle" / "ui_oracle.py"), "--accept-tos", "--debug", "--label", args.label,
           "--script", str(BODY_DIR / "unit_tests_stock.lua"), "--extra-lua", str(desc), "--seconds", str(args.seconds), "--lock-wait", str(args.lock_wait)]
    print("+", " ".join(cmd), flush=True)
    status = subprocess.run(cmd, cwd=ROOT).returncode
    shutil.rmtree(work, ignore_errors=True)
    runs = sorted(set(UI_RESULTS.glob(f"{args.label}-*")) - before, key=lambda p: p.stat().st_mtime)
    if not runs:
        print("no result folder; the client did not run (status %s)" % status, file=sys.stderr)
        return status or 2
    run = runs[-1]
    rows = rs.read_rows(run / "mod_output.jsonl") if (run / "mod_output.jsonl").exists() else []
    data = rs.build("stock", rows, run / "client.log")
    result_meta = json.loads((run / "result.json").read_text()) if (run / "result.json").exists() else {}
    data["run"] = {"folder": run.name, "valid": result_meta.get("valid"), "created_utc": datetime.now(timezone.utc).isoformat(), "mode": args.mode,
                   "lua_errors_ours": result_meta.get("lua_errors_ours"), "audio_streams": result_meta.get("audio_streams"), "status": status}
    out = args.out or GOLDEN / run.name
    out.mkdir(parents=True, exist_ok=True)
    for item in ("mod_output.jsonl", "client.log", "result.json"):
        if (run / item).exists():
            shutil.copy(run / item, out / item)
    if (run / "shots").exists():
        shutil.copytree(run / "shots", out / "shots", dirs_exist_ok=True)
    (out / "results.json").write_text(json.dumps(data, indent=1) + "\n")
    (GOLDEN / "latest.json").write_text(json.dumps({"folder": str(out)}) + "\n")
    counts = {}
    for row in data["tests"].values():
        counts[row["result"]] = counts.get(row["result"], 0) + 1
    print(f"{'COMPLETE' if data['complete'] else 'INCOMPLETE'}: {len(data['tests'])} tests {counts} in {out}  blocked={data['blocked']}")
    return 0 if data["complete"] and not data["blocked"] else 2


if __name__ == "__main__":
    sys.exit(main())
