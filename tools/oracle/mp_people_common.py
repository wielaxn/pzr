#!/usr/bin/env python3
"""Shared helpers of the "people" research runs (chat, factions and safehouses, PvP): event log, packet decoding from the bot taps,
walking, and server-side Lua queries. Imported by mp_people_chat.py, mp_people_social.py and mp_people_pvp.py; not a tool on its own.
Events go to .local/golden/multiplayer/people/<run id>.jsonl (never committed).
"""
import json
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
import packets as P  # noqa: E402

OUT = ROOT / ".local" / "golden" / "multiplayer" / "people"
LUA_P = ("local function pl(n) local ps = getOnlinePlayers() for i = 0, ps:size() - 1 do local p = ps:get(i) "
         "if p:getUsername() == n then return p end end end ")


class Log:
    def __init__(self, name):
        OUT.mkdir(parents=True, exist_ok=True)
        self.path = OUT / f"{name}-{time.strftime('%Y%m%dT%H%M%S')}.jsonl"
        self.f = open(self.path, "a")

    def __call__(self, kind, **kw):
        rec = {"kind": kind, "t": round(time.time(), 3), **kw}
        self.f.write(json.dumps(rec, default=str) + "\n")
        self.f.flush()
        print(json.dumps(rec, default=str)[:400], flush=True)


def dec(direction, t, body):
    try:
        d, st = P.decode_body(direction, t, body)
        return d if st in ("full", "partial") else {"status": st, "hex": body.hex()[:80]}
    except Exception as e:  # noqa: BLE001
        return {"error": repr(e), "hex": body.hex()[:80]}


def since(run, user, t0, types=None):
    return [(ts, t, b) for ts, t, b in run.taps[user] if ts >= t0 and (types is None or t in types)]


def seen(run, user, t0, types, direction="s2c"):
    """Decoded packets of the given types a bot received after t0."""
    return [{"dt": round(ts - t0, 2), "type": t, "body": dec(direction, t, body), "len": len(body)} for ts, t, body in since(run, user, t0, types)]


def types_since(run, user, t0):
    out = {}
    for _, t, _ in since(run, user, t0):
        out[t] = out.get(t, 0) + 1
    return dict(sorted(out.items()))


def player_id(run, name):
    out = run.lua(LUA_P + f"local p = pl('{name}') if p then emit('id=' .. p:getOnlineID()) else emit('id=none') end")
    v = out[0].split("=")[1] if out else "none"
    return None if v == "none" else int(v)


def where(run, name):
    out = run.lua(LUA_P + f"local p = pl('{name}') if p then emit(string.format('%.2f %.2f %.1f', p:getX(), p:getY(), p:getZ())) else emit('none') end")
    if not out or out[0] == "none":
        return None
    return [float(v) for v in out[0].split()]


def walk(bot, dx, dy, speed=12.0):
    """Walk a bot by (dx, dy) tiles at 12 tiles per second (the speed check accepts it) and stand."""
    bot.walk_speed = speed
    bot.walk_to_and_wait(bot.x + dx, bot.y + dy, timeout=60, radius=1.0)
    bot.stand()
    bot.walk_speed = 1.6


def give(run, name, item_type):
    out = run.lua(LUA_P + f"local p = pl('{name}') local it = p:getInventory():AddItem('{item_type}') "
                  "if it then emit('item=' .. it:getID()) else emit('item=none') end")
    v = out[0].split("=")[1] if out else "none"
    return None if v == "none" else int(v)


def send(run, bot, t, body):
    run.send(bot, t, body)
