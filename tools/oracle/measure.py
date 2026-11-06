#!/usr/bin/env python3
"""Run a command and record wall time, peak resident memory per process class (runner, java, other) and the phases of
the stock server's log. Usage: python3 tools/oracle/measure.py [--label L] [--out FILE.json] -- COMMAND...
Samples the process tree with psutil every 0.5 s. Standard library plus psutil."""
import argparse, json, os, re, subprocess, sys, time
from pathlib import Path
import psutil

STAMP = re.compile(r"st:([\d,]+)>")
MARKERS = (("mod_load", "loading "), ("assets_start", "LOADING ASSETS: START"), ("assets_end", "LOADING ASSETS: FINISH"),
           ("world_start", "Loading world..."), ("meta_grid_done", "IsoMetaGrid.Create: finished"),
           ("server_started", "*** SERVER STARTED ****"))


def classify(p):
    try:
        name = p.name()
        cmd = " ".join(p.cmdline())
    except psutil.Error:
        return None
    if name.startswith("java"):
        return "java"
    if "python" in name:
        return "python"
    return "other"


def sample(root):
    sums = {"java": 0, "python": 0, "other": 0}
    try:
        procs = [root] + root.children(recursive=True)
    except psutil.Error:
        return sums
    for p in procs:
        kind = classify(p)
        if kind:
            try:
                sums[kind] += p.memory_info().rss
            except psutil.Error:
                pass
    return sums


def phases_of(log_path):
    """Server-clock phases (seconds) from the `st:` stamps of a server log."""
    first = last = None
    marks = {}
    with open(log_path, "rb") as f:
        for raw in f:
            m = STAMP.search(raw[:120].decode(errors="replace"))
            if not m:
                continue
            t = int(m.group(1).replace(",", ""))
            first = t if first is None else first
            last = t
            line = raw[:200].decode(errors="replace")
            for key, needle in MARKERS:
                if key not in marks and needle in line and (key != "mod_load" or "Mod" in line[:12]):
                    marks[key] = t
    out = {k: round((v - first) / 1000, 2) for k, v in marks.items()}
    if last is not None and first is not None:
        out["last_stamp"] = round((last - first) / 1000, 2)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--label", default="")
    ap.add_argument("--out", type=Path)
    ap.add_argument("cmd", nargs=argparse.REMAINDER)
    args = ap.parse_args()
    cmd = args.cmd[1:] if args.cmd[:1] == ["--"] else args.cmd
    load0 = os.getloadavg()
    t0 = time.time()
    proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    root = psutil.Process(proc.pid)
    peak = {"java": 0, "python": 0, "other": 0}
    min_avail = psutil.virtual_memory().available
    java_seen = None
    import threading
    lines = []
    threading.Thread(target=lambda: [lines.append(l) for l in proc.stdout], daemon=True).start()
    while proc.poll() is None:
        s = sample(root)
        for k in peak:
            peak[k] = max(peak[k], s[k])
        if java_seen is None and s["java"]:
            java_seen = time.time() - t0
        min_avail = min(min_avail, psutil.virtual_memory().available)
        time.sleep(0.5)
    wall = time.time() - t0
    time.sleep(0.2)
    text = "".join(lines)
    res = {"label": args.label, "cmd": cmd, "wall_s": round(wall, 1), "exit": proc.returncode,
           "java_first_seen_s": java_seen and round(java_seen, 1),
           "peak_rss_mb": {k: round(v / 2**20) for k, v in peak.items()},
           "load_start": load0, "load_end": os.getloadavg(), "min_available_gb": round(min_avail / 2**30, 1)}
    m = re.search(r"-> (\S+)", text)
    if m and (Path(m.group(1)) / "meta.json").exists():
        d = Path(m.group(1))
        meta = json.loads((d / "meta.json").read_text())
        res["run_wall_s"] = meta.get("wall_s")
        res["valid"] = meta.get("valid")
        if (d / "server.log").exists():
            res["server_phases_s"] = phases_of(d / "server.log")
    res["output_tail"] = text.splitlines()[-4:]
    print(json.dumps(res, indent=1))
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(json.dumps(res, indent=1) + "\n")


if __name__ == "__main__":
    main()
