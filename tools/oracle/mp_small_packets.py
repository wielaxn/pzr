#!/usr/bin/env python3
"""Oracle checks of the small client-to-server packets of spec/protocol/packets-misc.md (91 drink, 95 remove blood, 96 wake up player,
42 not required in zip) and of the capability gate (a plain user sends a packet that needs a capability).

    python3 tools/oracle/mp_small_packets.py [--port 27740]

Two bots at the spawn on a normal (not debug) server. Results as JSON lines to .local/golden/multiplayer/small/<run id>.jsonl.
Never touches ~/Zomboid. Standard library only besides the repository's bot.
"""
import argparse
import json
import struct
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
from mp_run import MpRun  # noqa: E402

OUT = ROOT / ".local" / "golden" / "multiplayer" / "small"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=27740)
    a = ap.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    with MpRun(a.port, debug=False) as run:
        f = open(OUT / f"{run.run_id}.jsonl", "w")

        def emit(kind, **kw):
            f.write(json.dumps({"kind": kind, **kw}) + "\n")
            f.flush()
            print(kind, json.dumps(kw)[:300], flush=True)

        A, B = run.bot("ann"), run.bot("bob")
        time.sleep(2)
        # --- drink (91): u8 player index, f32 amount; the server removes that much thirst
        emit("thirst_set", out=run.lua("local p=getOnlinePlayers():get(0) p:getStats():set(CharacterStat.THIRST, 0.6) emit(tostring(p:getStats():get(CharacterStat.THIRST)))"))
        run.send(A, 91, struct.pack(">Bf", 0, 0.25))
        time.sleep(1.5)
        emit("thirst_after_drink_0.25", out=run.lua("emit(tostring(getOnlinePlayers():get(0):getStats():get(CharacterStat.THIRST)))"))
        run.send(A, 91, struct.pack(">Bf", 0, -0.2))
        time.sleep(1.5)
        emit("thirst_after_drink_minus_0.2", out=run.lua("emit(tostring(getOnlinePlayers():get(0):getStats():get(CharacterStat.THIRST)))"))
        run.send(A, 91, struct.pack(">Bf", 3, 0.25))
        time.sleep(1.0)
        emit("drink_bad_slot_sent", kicked=bool(run.kicked(A)))
        # --- remove blood (95): f32 x, y, z of a loaded square, bool only-wall; relayed to relevant others, not to the sender
        t0 = time.time()
        sq = (int(A.x), int(A.y), 0)
        run.send(A, 95, struct.pack(">fffB", sq[0] + 0.0, sq[1] + 0.0, 0.0, 0))
        time.sleep(1.5)
        got = [(round(ts - t0, 2), body.hex()) for ts, t, body in run.taps["bob"] if t == 95 and ts >= t0]
        mine = [1 for ts, t, body in run.taps["ann"] if t == 95 and ts >= t0]
        emit("remove_blood_relay", square=sq, bob_received=got, ann_received=len(mine))
        t0 = time.time()
        run.send(A, 95, struct.pack(">fffB", 1.0, 1.0, 0.0, 0))          # a square that is not loaded
        time.sleep(1.5)
        emit("remove_blood_unloaded_square", bob_received=len([1 for ts, t, b in run.taps["bob"] if t == 95 and ts >= t0]))
        # --- wake up (96): i16 player (slot from the client, online id on the relay)
        emit("asleep_set", out=run.lua("local p=getOnlinePlayers():get(0) p:setAsleep(true) emit(tostring(p:isAsleep()))"))
        t0 = time.time()
        run.send(A, 96, struct.pack(">h", 0))
        time.sleep(1.5)
        emit("wake_up", asleep_after=run.lua("emit(tostring(getOnlinePlayers():get(0):isAsleep()))"),
             bob_received=[(round(ts - t0, 2), body.hex()) for ts, t, body in run.taps["bob"] if t == 96 and ts >= t0],
             ann_received=len([1 for ts, t, b in run.taps["ann"] if t == 96 and ts >= t0]))
        # --- not required in zip (42): i32 count, i32 request numbers
        run.send(A, 42, struct.pack(">ii", 1, 99999))
        time.sleep(1.0)
        emit("not_required_sent", kicked=bool(run.kicked(A)))
        # --- capability gate: a plain user sends ban/unban (232), then a packet with no gate and no handler
        log0 = (run.cache / "server.log").stat().st_size
        run.send(A, 232, b"\x00")
        time.sleep(2.0)
        text = (run.cache / "server.log").read_bytes()[log0:].decode(errors="replace")
        emit("capability_gate_232", kicked=str(run.kicked(A)), log=[ln[:200] for ln in text.splitlines() if "apab" in ln or "heat" in ln or "kick" in ln.lower()][:10])
        f.close()


if __name__ == "__main__":
    main()
