#!/usr/bin/env python3
"""Takes audio call traces of the stock client: one command, N runs, silent by construction.

    python3 tools/audio/trace_stock.py --scenario ui_menu_click [--runs 2] [--keep-scratch]

For each run: the stock client starts at its main menu through tools/oracle/ui_oracle.py (GPU route on a hidden gamescope, scratch profile, no route to
the sound server, ALSA null, the pactl stream watch) with the trace shim (tools/audio/trace_shim) preloaded into its JVM. The shim forces FMOD's no-sound
output and logs every FMOD call as `pzr-audio-trace/1`. The scenario's Lua script (tools/parity/audio_trace/scenario.toml) drives the menu and writes a
`mark` line per step; the marks and the game frame are merged into the trace, the validity checks run (docs/design/audio.md, section 6) and the result goes to

    .local/golden/audio/<scenario>-<run id>/{trace.jsonl, meta.json, summary.txt}        (a run that fails a check: .local/golden/audio/discarded/)

The client lock .local/client.lock is held for the whole batch (the runs start with --lock-held) and every run sits behind the resource guard
(tools/oracle/resource_guard.py). Never touches ~/Zomboid, the real display or the real audio server. Python 3.11+, standard library only.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
import audio_trace as T  # noqa: E402

SCENARIO_FILE = ROOT / "tools" / "parity" / "audio_trace" / "scenario.toml"
GOLDEN_ROOT = ROOT / ".local" / "golden" / "audio"
SHIM_DIR = ROOT / ".local" / "audio" / "trace_shim"
SHIM_SOURCES = ROOT / "tools" / "audio" / "trace_shim"
SHIM_LIBRARY = SHIM_DIR / "libpzr_audio_trace.so"
SCRATCH = ROOT / ".local" / "scratch" / "audiotrace"
MARK_TAG = "mark"


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def load_scenario(name):
    scenarios = tomllib.loads(SCENARIO_FILE.read_text()).get("scenarios", {})
    if name not in scenarios:
        raise SystemExit(f"no scenario {name!r} in {SCENARIO_FILE} (have: {', '.join(scenarios)})")
    return scenarios[name]


def shim_is_current():
    if not SHIM_LIBRARY.exists():
        return False
    built = SHIM_LIBRARY.stat().st_mtime
    return all(p.stat().st_mtime <= built for p in SHIM_SOURCES.iterdir() if p.suffix in (".c", ".S", ".h", ".tsv", ".py") and p.name != "selftest_child.py")


def ensure_shim():
    if not shim_is_current():
        subprocess.run([sys.executable, str(SHIM_SOURCES / "build.py")], check=True)


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def read_mod_output(path):
    """Marks (name, wall ms, game frame) and (ms, game frame) samples from the Lua mod's output lines."""
    marks, samples, states = [], [], []
    for line in Path(path).read_text(errors="replace").splitlines():
        try:
            row = json.loads(line)
        except json.JSONDecodeError:
            continue
        if "ms" in row and "f" in row:
            samples.append((row["ms"], row["f"]))
        if row.get("kind") == "probe" and row.get("tag") == MARK_TAG:
            marks.append({"name": row["d"]["name"], "ms": row["ms"], "gf": row["f"]})
        if row.get("kind") == "state":
            states.append((row["ms"], row["f"], row["state"]))
    if states and marks:
        marks += T.state_marks(states, max(m["ms"] for m in marks))
    return marks, samples


def run_ui_oracle(scenario_name, scenario, run_id, raw_trace):
    out = ROOT / "tools" / "oracle"
    cmd = [sys.executable, str(out / "resource_guard.py"), "run", "--role", "ui", "--label", "audio-trace", "--",
           sys.executable, str(out / "ui_oracle.py"), "--accept-tos", "--lock-held", "--label", f"audio-{scenario_name}", "--run-id", run_id,
           "--audio-trace", str(raw_trace), "--script", str(ROOT / scenario["script"]), "--seconds", str(scenario.get("seconds", 200))]
    print("+", " ".join(cmd[4:]), flush=True)
    return subprocess.run(cmd, cwd=ROOT).returncode


def finish_run(scenario_name, scenario, run_id, raw_trace, status):
    """Merges marks into the raw trace, checks it and files it. Returns (folder, valid)."""
    ui_dir = ROOT / ".local" / "ui" / f"audio-{scenario_name}-{run_id}"
    ui_result = json.loads((ui_dir / "result.json").read_text()) if (ui_dir / "result.json").exists() else {}
    problems = []
    if not raw_trace.exists():
        problems.append("no trace file (the shim did not load or FMOD was never called)")
        checks = []
        merged_rows = []
    else:
        trace = T.read_trace(raw_trace)
        marks, samples = read_mod_output(ui_dir / "mod_output.jsonl") if (ui_dir / "mod_output.jsonl").exists() else ([], [])
        merged_rows = T.add_marks(trace.rows, marks, samples)
        merged = _rebuild(merged_rows, raw_trace)
        checks = T.validity(merged, scenario["required_marks"], ui_result.get("audio_streams", []))
    if status != 0 or not ui_result.get("valid"):
        problems.append(f"ui oracle run not valid (exit {status}): {ui_result.get('error') or ui_result.get('script_errors') or 'see ' + str(ui_dir)}")
    if ui_result.get("lua_errors_game"):
        problems.append(f"the game's own Lua raised {ui_result['lua_errors_game']} errors in the run: {ui_result.get('lua_errors_game_samples')}")
    valid = not problems and T.all_valid(checks)
    folder = (GOLDEN_ROOT if valid else GOLDEN_ROOT / "discarded") / f"{scenario_name}-{run_id}"
    folder.mkdir(parents=True, exist_ok=True)
    if merged_rows:
        (folder / "trace.jsonl").write_text("".join(json.dumps(r, separators=(",", ":")) + "\n" for r in merged_rows))
        (folder / "summary.txt").write_text("\n".join(_summary_lines(folder / "trace.jsonl")) + "\n")
    meta = {"scenario": scenario_name, "run_id": run_id, "valid": valid, "problems": problems, "checks": checks, "ui_run": str(ui_dir.relative_to(ROOT)),
            "shim_sha256": sha256(SHIM_LIBRARY), "format": T.FORMAT, "written_utc": datetime.now(timezone.utc).isoformat(),
            "volumes": "game defaults (the shim forces the no-sound output)"}
    (folder / "meta.json").write_text(json.dumps(meta, indent=1) + "\n")
    return folder, valid, checks, problems


def _rebuild(rows, path):
    trace = T.Trace(Path(path))
    for row in rows:
        kind = row.get("k")
        trace.rows.append(row)
        {"header": lambda r: trace.header.update(r), "call": trace.calls.append, "info": trace.infos.append, "mark": trace.marks.append,
         "thread": trace.threads.append, "end": lambda r: setattr(trace, "end", r)}.get(kind, lambda r: None)(row)
    return trace


def _summary_lines(path):
    from trace_summary import format_table
    return format_table(T.read_trace(path))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scenario", required=True)
    ap.add_argument("--runs", type=int, default=1)
    ap.add_argument("--lock-wait", type=int, default=1800)
    ap.add_argument("--keep-scratch", action="store_true", help="keep the raw shim traces in .local/scratch/audiotrace/")
    args = ap.parse_args()
    scenario = load_scenario(args.scenario)
    ensure_shim()
    screens = load_module("pzr_screens_runner", ROOT / "tools" / "oracle" / "screens.py")
    SCRATCH.mkdir(parents=True, exist_ok=True)
    lock = screens.Lock(args.lock_wait, lambda msg: print(msg, flush=True))
    results = []
    try:
        for n in range(args.runs):
            run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
            raw = SCRATCH / f"{args.scenario}-{run_id}.jsonl"
            status = run_ui_oracle(args.scenario, scenario, run_id, raw)
            folder, valid, checks, problems = finish_run(args.scenario, scenario, run_id, raw, status)
            results.append((folder, valid))
            print(f"{'VALID' if valid else 'DISCARDED'}: {folder}")
            for c in checks:
                print(f"  {'ok ' if c['ok'] else 'FAIL'} {c['check']}: {c['message']}")
            for p in problems:
                print(f"  problem: {p}")
            if not args.keep_scratch:
                raw.unlink(missing_ok=True)
    finally:
        lock.release()
    return 0 if results and all(v for _, v in results) else 2


if __name__ == "__main__":
    sys.exit(main())
