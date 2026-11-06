#!/usr/bin/env python3
"""Damage, anti-cheat and packet-type experiments on the stock dedicated server with protocol bots (spec writer research).

    python3 tests/oracle/ownership/net_run.py PHASE [PHASE ...] [--debug] [--port N] [--ini KEY=VALUE]

Builds on own_run.py (scratch server with the PzrOwn.lua command mod, Lua blocks run by the driver). Adds a logging
UDP proxy in front of the server so every session is also a capture (.local/captures/net-<run id>/datagrams.jsonl, readable by
tools/protocol/roundtrip.py), taps every packet a bot receives, and sends combat and item packets built with
tools/protocol/packets.py. Results: .local/golden/ownership/<run id>/events.jsonl. Never touches ~/Zomboid. The server and
the proxy are stopped by their exact process groups at the end.
"""
import argparse
import json
import math
import os
import signal
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
sys.path.insert(0, str(HERE))
import own_run  # noqa: E402
import packets as P  # noqa: E402
import wire as W  # noqa: E402
from bot import Bot  # noqa: E402

TSV = ROOT / "spec" / "protocol" / "packet-ids.tsv"
PROXY_OFFSET = 100


def packet_sending():
    """(reliability, channel) per type id from the packet table."""
    out = {}
    for line in TSV.read_text().splitlines()[1:]:
        c = line.split("\t")
        out[int(c[0])] = (int(c[4]), int(c[5]))
    return out


SENDING = packet_sending()


class NetRun(own_run.Run):
    def __init__(self, args):
        super().__init__(args)
        self.proxy = None
        self.cap = ROOT / ".local" / "captures" / f"net-{self.run_id}"
        self.taps = {}

    def start_server(self):
        super().start_server()
        self.cap.mkdir(parents=True)
        log = open(self.cap / "proxy.log", "wb")
        self.proxy = subprocess.Popen(
            [sys.executable, str(ROOT / "tools" / "protocol" / "proxy.py"), "--listen", str(self.args.port + PROXY_OFFSET),
             "--server", f"127.0.0.1:{self.args.port}", "--out", str(self.cap), "--idle", "600"],
            stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        time.sleep(1.0)

    def stop_server(self):
        if self.proxy and self.proxy.poll() is None:
            os.killpg(self.proxy.pid, signal.SIGTERM)
            try:
                self.proxy.wait(10)
            except subprocess.TimeoutExpired:
                os.killpg(self.proxy.pid, signal.SIGKILL)
        super().stop_server()

    def add_bot(self, user, **kw):
        b = Bot("127.0.0.1", self.args.port + PROXY_OFFSET, user, "pw" + user, forename=user, surname="Net", keep_packets=0, **kw)
        tap = self.taps[user] = []
        orig = b._handle

        def tapped(t, body, _orig=orig, _tap=tap):
            _tap.append((time.time(), t, bytes(body)))
            return _orig(t, body)
        b._handle = tapped          # installed before connect: the chat and world set-up packets are kept too
        b.connect(240)
        ok = b.wait_for_world(240)
        self.event("bot_in_world", user=user, ok=ok, pos=(round(b.x, 2), round(b.y, 2)), online_id=b.online_id)
        self.bots.append(b)
        return b

    # ------------------------------------------------------------------ helpers
    def since(self, user, t0, types=None):
        return [(ts, t, b) for ts, t, b in self.taps[user] if ts >= t0 and (types is None or t in types)]

    def decoded(self, user, t0, types, direction="s2c"):
        out = []
        for ts, t, body in self.since(user, t0, types):
            d, st = P.decode_body(direction, t, body)
            out.append({"t": round(ts - t0, 2), "type": t, "status": st, "len": len(body), "body": d})
        return out

    def kicked(self, bot):
        return bot.kicked or bot.denied or bot.closed_reason

    @staticmethod
    def send(bot, type_id, body):
        if isinstance(body, dict):
            body = P.encode_body("c2s", type_id, body)
        rel, chan = SENDING.get(type_id, (W.RELIABLE, 0))
        bot.send_packet(type_id, body, reliability=rel, channel=chan)

    def server_log_lines(self, pattern):
        p = self.cache / "server.log"
        if not p.exists():
            return []
        return [ln for ln in p.read_text(errors="replace").splitlines() if pattern in ln]


def lua_vals(out):
    """Parse 'key=value' tokens of one emitted line into a dict (values kept as strings)."""
    d = {}
    for tok in " ".join(out).split():
        if "=" in tok:
            k, v = tok.split("=", 1)
            d[k] = v
    return d


def fnum(s, default=None):
    try:
        return float(s)
    except (TypeError, ValueError):
        return default


# ---------------------------------------------------------------------- hit report builders

def base_attacker(online_id, kind, **over):
    d = {"id": online_id, "kind": kind, "flags": 0, "reaction": "", "player_reaction": "", "zombie_reaction": "",
         "player_flags": 0, "charge": 0.0, "perk_aiming": 0.0, "combat_speed": 1.0, "attack_type": 6,
         "attack_vars": {"flags": 0, "target_on_ground": {"kind": 0, "id": 0}, "charge": 0.0, "recoil_delay": 0,
                         "standing": [], "prone": []},
         "hit_list": []}
    d.update(over)
    return d


def zombie_part(zombie_id, **over):
    d = {"id": zombie_id, "kind": 2, "flags": 0, "reaction": "", "player_reaction": "", "zombie_reaction": "",
         "zombie_flags": 0, "attack_outcome": "", "attack_position": ""}
    d.update(over)
    return d


def hit_entry(damage, force=0.5, dx=1.0, dy=0.0, head=0, legs=0, ignore=0):
    return {"force": force, "dir_x": dx, "dir_y": dy, "hit_head": head, "hit_legs": legs, "ignore_damage": ignore,
            "remove_knife": 0, "damage": damage}


def hit_zombie_packet(slot, weapon, attacker_id, zombie_id, damage, **over):
    rep = {"type": P.packets_second.HIT_ZOMBIE, "attacker": base_attacker(attacker_id, 1), "weapon": weapon,
           "hits": [hit_entry(damage)], "tracers": [], "target": zombie_part(zombie_id),
           "fall": {"x": 0.0, "y": 0.0, "z": 0, "direction": 0.0}}
    rep.update(over)
    return {"player": slot, "weapon": weapon, "reports": [rep]}


def hit_player_packet(slot, weapon, attacker_id, victim_id, damage, **over):
    rep = {"type": P.packets_second.HIT_PLAYER, "attacker": base_attacker(attacker_id, 1), "weapon": weapon,
           "hits": [hit_entry(damage)], "tracers": [], "target": base_attacker(victim_id, 1),
           "fall": {"x": 0.0, "y": 0.0, "z": 0, "direction": 0.0}}
    rep.update(over)
    return {"player": slot, "weapon": weapon, "reports": [rep]}


def zombie_bite_packet(zombie_id, target_id, body_part=3, bite_flags=2, reaction="Bite", **over):
    d = {"zombie": zombie_part(zombie_id), "target": base_attacker(target_id, 1), "bite_flags": bite_flags,
         "hit_direction": 0.0, "hit_reaction": reaction, "body_part": body_part}
    d.update(over)
    return d


# ---------------------------------------------------------------------- common server queries

LUA_PLAYER = ("local function pl(n) local ps = getOnlinePlayers() for i = 0, ps:size() - 1 do local p = ps:get(i) "
              "if p:getUsername() == n then return p end end end ")


def player_state(run, name):
    out = run.lua(LUA_PLAYER + f"local p = pl('{name}') if not p then emit('missing=1') return end local bd = p:getBodyDamage() "
                  "emit(string.format('hp=%.3f x=%.2f y=%.2f z=%.1f dead=%s id=%d', bd:getOverallBodyHealth(), p:getX(), p:getY(), p:getZ(), "
                  "tostring(p:isDead()), p:getOnlineID()))")
    return lua_vals(out)


def body_parts(run, name):
    out = run.lua(LUA_PLAYER + f"local p = pl('{name}') local bd = p:getBodyDamage() local s = '' "
                  "for i = 0, bd:getBodyParts():size() - 1 do local bp = bd:getBodyParts():get(i) "
                  "s = s .. string.format('%d:%.2f/%s%s%s%s ', i, bp:getHealth(), tostring(bp:scratched() and 's' or '-'), "
                  "tostring(bp:isCut() and 'c' or '-'), tostring(bp:bitten() and 'b' or '-'), tostring(bp:HasInjury() and 'i' or '-')) end emit(s)")
    return out[0] if out else ""


def zombie_state(run, zid):
    out = run.lua(f"local zl = getCell():getZombieList() for i = 0, zl:size() - 1 do local z = zl:get(i) if z:getOnlineID() == {zid} then "
                  "emit(string.format('zhp=%.4f zdead=%s zx=%.2f zy=%.2f onfloor=%s', z:getHealth(), tostring(z:isDead()), z:getX(), z:getY(), "
                  "tostring(z:isOnFloor()))) return end end emit('zmissing=1')")
    return lua_vals(out)


def spawn_zombie_at(run, x, y):
    """Spawn one zombie and return its online id (the newest in the cell list)."""
    run.spawn(x, y)
    time.sleep(1.5)
    out = run.lua("local zl = getCell():getZombieList() local best for i = 0, zl:size() - 1 do local z = zl:get(i) "
                  f"if math.abs(z:getX() - {x}) < 1.5 and math.abs(z:getY() - {y}) < 1.5 then best = z end end "
                  "if best then emit('zid=' .. best:getOnlineID()) else emit('zid=none') end")
    v = lua_vals(out).get("zid")
    return int(v) if v and v != "none" else None


def give_item(run, name, item_type):
    out = run.lua(LUA_PLAYER + f"local p = pl('{name}') local it = p:getInventory():AddItem('{item_type}') "
                  "if it then emit('item=' .. it:getID() .. ' type=' .. it:getFullType()) else emit('item=none') end")
    v = lua_vals(out)
    return int(v["item"]) if v.get("item", "none") != "none" else None, out


# ---------------------------------------------------------------------- phases


def phase_smoke(run):
    a = run.add_bot("botA")
    time.sleep(3)
    run.event("smoke", state=player_state(run, "botA"), parts=body_parts(run, "botA"))
    item, out = give_item(run, "botA", "Base.BaseballBat")
    run.event("gave", item=item, out=out)
    zid = spawn_zombie_at(run, int(a.x) + 3, int(a.y))
    run.event("zombie", zid=zid, state=zombie_state(run, zid) if zid else None)


PHASES = {"smoke": phase_smoke}


def register(name):
    def deco(fn):
        PHASES[name] = fn
        return fn
    return deco


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("phases", nargs="+")
    ap.add_argument("--debug", action="store_true", help="server in debug mode (the anti-cheat only logs)")
    ap.add_argument("--port", type=int, default=17321)
    ap.add_argument("--ini", action="append", default=[], metavar="KEY=VALUE")
    ap.add_argument("--keep-scratch", action="store_true")
    args = ap.parse_args(argv)
    sys.modules.setdefault("net_run", sys.modules["__main__"])
    import net_phases  # noqa: F401  (registers more phases)
    unknown = [p for p in args.phases if p not in PHASES]
    if unknown:
        raise SystemExit(f"unknown phases {unknown}; known: {sorted(PHASES)}")
    run = NetRun(args)
    try:
        run.start_server()
        run.event("server_up", run_id=run.run_id, debug=args.debug)
        for ph in args.phases:
            run.event("phase", name=ph)
            PHASES[ph](run)
    finally:
        run.close()
    print("results:", run.out, "capture:", run.cap)


if __name__ == "__main__":
    main(sys.argv[1:])
