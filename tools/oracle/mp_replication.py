#!/usr/bin/env python3
"""Replication measurements on the stock dedicated server with protocol bots (spec writer research for spec/protocol/replication.md).

    python3 tools/oracle/mp_replication.py [--port 27720] [PHASE ...]       phases: rates relevance zombies join leave

Starts one scratch server (debug mode, so the position checks only log) behind the logging proxy and runs the phases with
two to four bots. Results (JSON lines) go to .local/golden/multiplayer/replication/<run id>.jsonl; the capture of the run is in
.local/captures/net-<run id>. Phases:
  rates      two bots, one standing, one walking: packets and bytes per second and per type the server sends to the standing one
  relevance  a second bot is moved to chosen offsets (its reported position jumps); counts how many of its position relays reach
             the first bot, for view ranges 12, 13 and 20 of the receiver, on both axes and diagonally
  zombies    zombies placed east of a standing bot at growing distances; which of them the server announces and how often
  join       a third bot joins late: every packet type of the first seconds, what describes the other two players
  leave      a bot leaves and returns: what the others receive, where it comes back
Never touches ~/Zomboid. Python 3.11+, standard library only.
"""
import argparse
import json
import math
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
import packets as P  # noqa: E402
from mp_run import MpRun  # noqa: E402

OUT_DIR = ROOT / ".local" / "golden" / "multiplayer" / "replication"
T_PLAYER_UPDATE_R, T_PLAYER_UPDATE_U, T_STATE = 13, 14, 87


def emit(run, kind, **kw):
    rec = {"kind": kind, "t": round(time.time(), 3), **kw}
    run.out_file.write(json.dumps(rec) + "\n")
    run.out_file.flush()
    print(json.dumps(rec)[:240], flush=True)


def instrument_sends(bot, log):
    orig = bot.link.game

    def logged(type_id, body, rel, chan, _orig=orig, _log=log):
        _log.append((time.time(), type_id, len(body)))
        return _orig(type_id, body, rel, chan)
    bot.link.game = logged


def stats(taps, t0, t1, ids=None):
    """Per type: count, bytes (body), median gap between packets of that type."""
    by = {}
    for ts, t, body in taps:
        if t0 <= ts < t1 and (ids is None or t in ids):
            by.setdefault(t, []).append((ts, len(body)))
    out = {}
    for t, rows in sorted(by.items()):
        gaps = sorted(b[0] - a[0] for a, b in zip(rows, rows[1:]))
        out[t] = {"n": len(rows), "bytes": sum(r[1] for r in rows),
                  "per_s": round(len(rows) / (t1 - t0), 3),
                  "median_gap_s": round(gaps[len(gaps) // 2], 3) if gaps else None,
                  "min_gap_s": round(gaps[0], 3) if gaps else None, "max_gap_s": round(gaps[-1], 3) if gaps else None}
    return out


def sender_of(body):
    """Online id in the first field of a player update relay."""
    return int.from_bytes(body[:2], "big", signed=True)


def phase_rates(run):
    a, b = run.bot("ann"), run.bot("bob")
    sends = run.sends = {"ann": [], "bob": []}
    instrument_sends(a, sends["ann"]); instrument_sends(b, sends["bob"])
    time.sleep(2)
    t0 = time.time()
    time.sleep(30)                                         # both stand
    t1 = time.time()
    emit(run, "rates_idle", seconds=round(t1 - t0), s2c_to_bob=stats(run.taps["bob"], t0, t1),
         c2s_from_ann=stats([(s[0], s[1], b"\0" * s[2]) for s in sends["ann"]], t0, t1))
    a.walk_to(a.x + 30, a.y)
    t2 = time.time()
    time.sleep(18)
    a.walk_to(a.x - 30, a.y)
    time.sleep(18)
    t3 = time.time()
    emit(run, "rates_walk", seconds=round(t3 - t2), s2c_to_bob=stats(run.taps["bob"], t2, t3),
         c2s_from_ann=stats([(s[0], s[1], b"\0" * s[2]) for s in sends["ann"]], t2, t3))
    a.stand()
    emit(run, "rates_pos", ann=(round(a.x, 2), round(a.y, 2)), bob=(round(b.x, 2), round(b.y, 2)), ann_id=a.online_id, bob_id=b.online_id)


def sweep(run, receiver, mover, offsets, seconds=8):
    """Move `mover` to receiver + offset (its reported position jumps), shuffle it a tile back and forth, count relays at receiver."""
    rows = []
    mid = mover.online_id
    for dx, dy in offsets:
        mover._set_position(receiver.x + dx, receiver.y + dy, 0)
        mover.send_player_update()
        time.sleep(1.0)
        t0 = time.time()
        end = t0 + seconds
        k = 0
        while time.time() < end:
            k += 1
            mover.walk_to(receiver.x + dx + (1 if k % 2 else -1) * 1.5, receiver.y + dy)
            time.sleep(1.0)
        mover.stand()
        t1 = time.time()
        got = [(ts, t, body) for ts, t, body in run.taps[receiver.user][:] if t0 <= ts < t1 and t in (13, 14) ]
        other = {}
        for ts, t, body in run.taps[receiver.user][:]:
            if t0 <= ts < t1 and t not in (13, 14, 106, 168, 169, 170, 171, 172, 167, 62, 100):
                other[t] = other.get(t, 0) + 1
        sent = len([1 for s in getattr(run, "mover_sends", []) if t0 <= s[0] < t1])
        rows.append({"dx": dx, "dy": dy, "chebyshev": max(abs(dx), abs(dy)), "seconds": round(t1 - t0, 1),
                     "relays_13": len([g for g in got if g[1] == 13]), "relays_14": len([g for g in got if g[1] == 14]),
                     "other_types": other})
        emit(run, "relevance_row", receiver=receiver.user, view=receiver.view_range, **rows[-1])
    return rows


def phase_relevance(run):
    a = run.bot("ann")
    m = run.bot("mover", request_chunks=False)
    tests = [(40, 0), (62, 0), (63.5, 0), (64.5, 0), (66, 0), (80, 0), (0, 70), (60, 60), (65, 65), (-70, 0)]
    sweep(run, a, m, tests)
    m.close()
    c = run.bot("cora", view_range=20, request_chunks=False)
    m2 = run.bot("mover2", request_chunks=False)
    sweep(run, c, m2, [(70, 0), (90, 0), (95, 0), (97, 0), (110, 0)])
    m2.close(); c.close()
    d = run.bot("dora", view_range=12, request_chunks=False)
    m3 = run.bot("mover3", request_chunks=False)
    sweep(run, d, m3, [(62, 0), (66, 0)])


def phase_zombies(run):
    a = run.bot("ann")
    base = (int(a.x), int(a.y))
    dists = [6, 15, 30, 45, 55, 62, 70, 85]
    for d in dists:
        run.lua(f"addZombiesInOutfit({base[0] + d},{base[1]},0,1,'Generic01',0,false,false,false,false,false,false,1.0) emit('z{d}')")
    time.sleep(2)
    t0 = time.time()
    time.sleep(40)
    t1 = time.time()
    emit(run, "zombie_types", seconds=round(t1 - t0), s2c=stats(run.taps["ann"], t0, t1, ids={45, 46, 47, 48, 49, 50, 52, 53, 54, 55, 57}))
    seen = {}
    for ts, t, body in run.taps["ann"]:
        if ts < t0 or t not in (45, 48, 49):
            continue
        d, st = P.decode_body("s2c", t, body)
        if t == 45:
            for zid in d.get("ids", d.get("zombies", [])):
                seen.setdefault(("list", zid), 0)
                seen[("list", zid)] += 1
        else:
            for z in d.get("zombies", d.get("records", [])):
                zid = z.get("id", z.get("online_id"))
                rec = seen.setdefault((t, zid), {"n": 0, "x": z.get("x")})
                rec["n"] += 1
    emit(run, "zombie_seen", base=base, seen={f"{k[0]}:{k[1]}": v for k, v in seen.items()})
    rows = run.lua("local zl = getCell():getZombieList() for i=0,zl:size()-1 do local z=zl:get(i) emit(string.format('id=%d x=%.1f y=%.1f', z:getOnlineID(), z:getX(), z:getY())) end")
    emit(run, "zombie_ids", rows=rows)


def phase_join(run):
    a, b = run.bot("ann"), run.bot("bob")
    a.walk_to(a.x + 10, a.y)
    time.sleep(5)
    t0 = time.time()
    c = run.bot("cora")
    t1 = time.time()
    time.sleep(10)
    t2 = time.time()
    first = run.taps["cora"]
    emit(run, "join_types", first_phase_seconds=round(t1 - t0, 1), s2c_during_login=stats(first, t0, t1), s2c_next_10s=stats(first, t1, t2))
    # packets that describe other players right after the player-connect (id 7 connected player, 87, 13, 16..18, 170 ...)
    emit(run, "join_players", ann=(a.online_id, round(a.x, 1)), bob=(b.online_id, round(b.x, 1)), cora=(c.online_id, round(c.x, 1)),
         order=[(round(ts - t0, 2), t) for ts, t, body in first if t in (7, 13, 14, 16, 17, 18, 87, 170, 19, 187, 269, 270, 275, 277, 222)][:80])


def phase_leave(run):
    a, b = run.bot("ann"), run.bot("bob")
    b.walk_to(b.x + 6, b.y)
    time.sleep(8)
    pos = (round(b.x, 2), round(b.y, 2))
    t0 = time.time()
    b.close()
    time.sleep(6)
    t1 = time.time()
    emit(run, "leave_seen_by_ann", bob_pos=pos, s2c=stats(run.taps["ann"], t0, t1))
    t2 = time.time()
    b2 = run.bot("bob")
    t3 = time.time()
    time.sleep(5)
    emit(run, "return", back_at=(round(b2.x, 2), round(b2.y, 2)), left_at=pos, online_id=(b2.online_id), ann_s2c=stats(run.taps["ann"], t2, time.time()))


PHASES = {"rates": phase_rates, "relevance": phase_relevance, "zombies": phase_zombies, "join": phase_join, "leave": phase_leave}


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("phases", nargs="*")
    ap.add_argument("--port", type=int, default=27720)
    ap.add_argument("--no-debug", action="store_true")
    args = ap.parse_args(argv)
    names = args.phases or list(PHASES)
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    for name in names:                       # a fresh server for each phase: bots of one phase never leak into the next
        with MpRun(args.port, debug=not args.no_debug) as run:
            run.out_file = open(OUT_DIR / f"{run.run_id}.jsonl", "a")
            emit(run, "phase", name=name, run_id=run.run_id)
            try:
                PHASES[name](run)
            finally:
                run.out_file.close()


if __name__ == "__main__":
    main(sys.argv[1:])
