#!/usr/bin/env python3
"""Second half of the persistence measurement (see mp_persist.py): start the stock server again on a kept cache directory and
log the same account in. Prints where the character appears, what the inventory holds (via the command mod), the world time, and
the zombie list, so that they can be compared with the values printed by the first run.

    python3 tools/oracle/mp_persist_restart.py <cachedir of the first run> [--port 27732]
"""
import argparse
import json
import os
import signal
import subprocess
import sys
import time
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
from mp_run import SlotLock  # noqa: E402
from bot import Bot  # noqa: E402


def read_rows(cache):
    p = cache / "Lua" / "pzr_own_out.txt"
    rows = []
    for line in p.read_text(errors="replace").splitlines() if p.exists() else []:
        try:
            rows.append(json.loads(line))
        except ValueError:
            pass
    return rows


def lua(cache, text, n, wait=30):
    cid = f"r{n}"
    with open(cache / "Lua" / "pzr_own_cmd.txt", "a") as f:
        f.write(f"--@@ {cid}\nlocal emit = ...\n{text}\n")
    t0 = time.time()
    while time.time() - t0 < wait:
        rows = read_rows(cache)
        if any(r.get("kind") == "done" and r.get("id") == cid for r in rows):
            return [r["text"] for r in rows if r.get("id") == cid and r.get("kind") in ("out", "err")]
        time.sleep(0.3)
    return ["timeout"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("cache")
    ap.add_argument("--port", type=int, default=27732)
    a = ap.parse_args()
    cache = Path(a.cache)
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    inst = Path(cfg["install"]["oracle"])
    ini = cache / "Server" / "pzr_own.ini"
    text = ini.read_text()
    import re
    text = re.sub(r"(?m)^DefaultPort=.*$", f"DefaultPort={a.port}", text)
    text = re.sub(r"(?m)^UDPPort=.*$", f"UDPPort={a.port + 1}", text)
    ini.write_text(text)
    (cache / "Lua" / "pzr_own_out.txt").write_text("")
    slot = SlotLock()
    proc = subprocess.Popen(["bash", str(inst / "start-server.sh"), f"-cachedir={cache}", "-servername", "pzr_own", "-adminpassword", "pzr-own",
                             "-nosteam", "-seed=pzr"], stdin=subprocess.PIPE, stdout=open(cache / "server2.log", "wb"),
                            stderr=subprocess.STDOUT, start_new_session=True)
    try:
        t0 = time.time()
        while time.time() - t0 < 240 and not any(r.get("kind") == "start" for r in read_rows(cache)):
            time.sleep(1)
        out = {}
        b = Bot("127.0.0.1", a.port, "ann", "pwann", forename="ann", surname="Mp", keep_packets=0)
        b.connect(240)
        b.wait_for_world(240)
        out["back_at"] = (round(b.x, 2), round(b.y, 2))
        out["inventory"] = lua(cache, "local p=getOnlinePlayers():get(0) local inv=p:getInventory():getItems() local s='' for i=0,inv:size()-1 do s=s..inv:get(i):getFullType()..',' end emit(s)", 1)
        out["time_after"] = lua(cache, "local t=getGameTime() emit(string.format('day=%d month=%d hour=%.3f year=%d', t:getDay(), t:getMonth(), t:getTimeOfDay(), t:getYear()))", 2)
        out["zombies"] = lua(cache, "local zl=getCell():getZombieList() for i=0,zl:size()-1 do local z=zl:get(i) emit(string.format('%.1f,%.1f', z:getX(), z:getY())) end", 3)
        out["world_item_axe_near"] = lua(cache, "local sq=getCell():getGridSquare(10648,9400,0) emit(sq and tostring(sq:getObjects():size()) or 'nosq')", 4)
        b.close()
        proc.stdin.write(b"quit\n"); proc.stdin.flush()
        proc.wait(60)
        print(json.dumps(out, indent=1))
    finally:
        if proc.poll() is None:
            os.killpg(proc.pid, signal.SIGTERM)
        slot.release()


if __name__ == "__main__":
    main()
