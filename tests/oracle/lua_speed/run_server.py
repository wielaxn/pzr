#!/usr/bin/env python3
"""Runs server_bench.lua in the stock server (explore scenario) pinned to given cpus, and records the server process's
resident memory every second, its JVM command line and the load average, next to the run's golden folder.

    python3 tests/oracle/lua_speed/run_server.py --cpus 18-22,24,25 --port 21261 --out .local/lua_speed/server_run1.json
"""
import argparse, json, os, re, subprocess, sys, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def java_pids():
    out = {}
    for p in os.listdir("/proc"):
        if p.isdigit():
            try:
                cmd = Path(f"/proc/{p}/cmdline").read_bytes().replace(b"\0", b" ").decode(errors="replace")
            except OSError:
                continue
            if "oracle-install/jre64/bin/java" in cmd and "GameServer" in cmd:
                out[int(p)] = cmd
    return out


def rss_kb(pid):
    try:
        for line in Path(f"/proc/{pid}/status").read_text().splitlines():
            if line.startswith("VmRSS:"):
                return int(line.split()[1])
    except OSError:
        return None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cpus", required=True)
    ap.add_argument("--port", default="21261")
    ap.add_argument("--out", required=True)
    ap.add_argument("--probe", default=str(ROOT / "tests/oracle/lua_speed/server_bench.lua"))
    a = ap.parse_args()
    before = set(java_pids())
    load0 = os.getloadavg()
    cmd = ["taskset", "-c", a.cpus, sys.executable, str(ROOT / "tools/oracle/run.py"), "--scenario", "explore",
           "--probe-lua", a.probe, "--port", a.port, "--timeout", "900"]
    p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    pid, series, jcmd, load_max = None, [], "", 0.0
    t0 = time.time()
    while p.poll() is None:
        if pid is None:
            new = [k for k in java_pids() if k not in before]
            if new:
                pid = new[0]
                jcmd = java_pids().get(pid, "")
        if pid:
            r = rss_kb(pid)
            if r:
                series.append([round(time.time() - t0, 1), r])
        load_max = max(load_max, os.getloadavg()[0])
        time.sleep(1)
    text = p.stdout.read()
    m = re.search(r"VALID -> (\S+)", text)
    res = {"returncode": p.returncode, "golden": m.group(1) if m else None, "java_pid": pid, "java_cmdline": jcmd,
           "load_start": load0, "load_end": os.getloadavg(), "load1_max": load_max, "rss_kb_series": series,
           "rss_kb_peak": max((x[1] for x in series), default=None), "runner_output": text[-1500:]}
    Path(a.out).write_text(json.dumps(res))
    print(m.group(0) if m else "NOT VALID", "rss peak kb", res["rss_kb_peak"], "load max", load_max)


main()
