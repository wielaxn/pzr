#!/usr/bin/env python3
"""Zombie report relay range (spec/protocol/replication.md R1.5): a bot that owns a zombie reports it with packet 46 and a second bot, placed at growing
distances from the zombie, counts the zombie synchronisation records (48, 49) that name that zombie.

    python3 tools/oracle/mp_zombie_relay.py [--port 27750]

Results as JSON lines to .local/golden/multiplayer/replication/zombie-relay-<run id>.jsonl. Debug mode server (jumps of the second bot are not checked).
"""
import argparse
import json
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
import packets as P  # noqa: E402
from mp_run import MpRun  # noqa: E402

OUT = ROOT / ".local" / "golden" / "multiplayer" / "replication"
DISTANCES = [40, 58, 59.5, 60.5, 62, 70]
SECONDS = 9


def record(zid, x, y):
    return {"id": zid, "update": 0, "x": x, "y": y, "outfit": 0, "health": 1000, "walk_type": 1, "direction": 0.0, "skin": 0}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=27750)
    a = ap.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    with MpRun(a.port, debug=True) as run:
        f = open(OUT / f"zombie-relay-{run.run_id}.jsonl", "w")

        def emit(kind, **kw):
            f.write(json.dumps({"kind": kind, **kw}) + "\n")
            f.flush()
            print(kind, json.dumps(kw)[:300], flush=True)

        A = run.bot("ann")
        zx, zy = int(A.x) + 10, int(A.y)
        run.lua(f"addZombiesInOutfit({zx},{zy},0,1,'Generic01',0,false,false,false,false,false,false,1.0) emit('placed')")
        time.sleep(2)
        out = run.lua("local zl=getCell():getZombieList() for i=0,zl:size()-1 do local z=zl:get(i) if math.abs(z:getX()-%d)<2 and math.abs(z:getY()-%d)<2 then emit('zid='..z:getOnlineID()) end end" % (zx, zy))
        zid = int(out[0].split("=")[1])
        emit("zombie", id=zid, at=(zx, zy))
        owned = [i for ts, t, b in run.taps["ann"] if t == 45 for i in P.decode_body("s2c", 45, b)[0]["owned"]]
        emit("owned_by_ann", yes=zid in owned)
        B = run.bot("bob", request_chunks=False)
        for d in DISTANCES:
            B._set_position(zx + d, zy, 0)
            B.send_player_update()
            time.sleep(1.5)
            t0 = time.time()
            n = 0
            while time.time() - t0 < SECONDS:
                A.send_packet(46, P.encode_body("c2s", 46, {"zombies": [record(zid, zx + 0.5, zy + 0.5)]}), 0, 0)
                time.sleep(0.5)
                n += 1
            seen = {48: 0, 49: 0}
            for ts, t, body in run.taps["bob"]:
                if t in (48, 49) and t0 <= ts < t0 + SECONDS + 1:
                    dd, st = P.decode_body("s2c", t, body)
                    seen[t] += sum(1 for z in dd.get("zombies", []) if z["id"] == zid)
            emit("relay", distance=d, reports_sent=n, records_48=seen[48], records_49=seen[49])
        f.close()


if __name__ == "__main__":
    main()
