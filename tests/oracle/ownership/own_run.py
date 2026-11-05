#!/usr/bin/env python3
"""Ownership experiments on the stock dedicated server with protocol bots (spec writer research, written for this project).

    python3 tests/oracle/ownership/own_run.py PHASE [PHASE ...] [--debug] [--port N] [--label L]

Phases: zombies (one bot, zombies placed around it), two (two bots, ownership by distance and hand-over),
player (position acceptance: teleports and speed), health (server-side health change seen by the bot),
items (server-side world item and zombie removal seen by the bot). Starts a scratch server with the mod PzrOwn.lua (debug
mode lets the mod read the owner field of each zombie), runs the bots from tools/protocol/bot.py, writes everything to
.local/golden/ownership/<run id>/ (events.jsonl with the bots' packet counts, world.jsonl with the server's view).
Never touches ~/Zomboid. The server is stopped by its exact pid (process group) at the end.
"""
import argparse
import json
import math
import os
import shutil
import signal
import socket
import subprocess
import sys
import time
import tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
from bot import Bot  # noqa: E402

MOD_FILE = Path(__file__).with_name("PzrOwn.lua")
MOD_ID, SERVER_NAME = "pzr_own", "pzr_own"
INI = """Mods={mods}
Map=Muldraugh, KY
Open=true
UPnP=false
PauseEmpty=false
DefaultPort={port}
UDPPort={udp}
SpawnPoint=10640,9400,0
"""
SANDBOX = ("ZombieConfig = { PopulationMultiplier = 0.0, PopulationStartMultiplier = 0.0, PopulationPeakMultiplier = 0.0, "
           "RespawnMultiplier = 0.0 }")
PKT = {45: "zombie_list", 46: "zombie_sim_unrel", 47: "zombie_sim_rel", 48: "zombie_sync_unrel", 49: "zombie_sync_rel", 50: "zombie_delete",
       51: "zombie_request", 52: "zombie_stagger", 53: "zombie_death", 55: "zombie_control", 57: "zombie_fall", 129: "item_add_map",
       132: "item_remove_square", 125: "item_add_container", 126: "item_remove_container", 167: "player_damage", 168: "player_stats",
       169: "body_health", 170: "movement_injuries", 13: "player_update", 14: "player_update_other", 87: "char_state", 106: "clock",
       24: "body_damage_update", 152: "player_hit", 159: "zombie_hit_player", 120: "item_transaction", 100: "time_sync"}


class Run:
    def __init__(self, args):
        self.args = args
        cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
        self.inst = Path(cfg["install"]["oracle"])
        self.run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
        self.out = ROOT / ".local" / "golden" / "ownership" / self.run_id
        self.out.mkdir(parents=True)
        self.cache = Path(cfg["scratch"]["runs"]) / f"own-{self.run_id}"
        self.proc = None
        self.bots = []
        self.cmd_n = 0
        self.events = open(self.out / "events.jsonl", "w")
        self.read_pos = 0

    # ------------------------------------------------------------------ server
    def start_server(self):
        port = self.args.port
        mod = self.cache / "mods" / MOD_ID
        (self.cache / "Server").mkdir(parents=True)
        (self.cache / "Lua").mkdir()
        for d in ("common/media", "42/media/lua/server"):
            (mod / d).mkdir(parents=True)
        (mod / "42" / "mod.info").write_text(f"name=PZR Own Probe\nid={MOD_ID}\ndescription=Ownership probe. Test use only.\n")
        shutil.copy(MOD_FILE, mod / "42/media/lua/server/PzrOwn.lua")
        (self.cache / "Server" / f"{SERVER_NAME}.ini").write_text(INI.format(mods=MOD_ID, port=port, udp=port + 1) + "".join(
            kv + "\n" for kv in self.args.ini))
        (self.cache / "Server" / f"{SERVER_NAME}_SandboxVars.lua").write_text("SandboxVars = {\n    " + SANDBOX + ",\n}\n")
        env = dict(os.environ)
        if self.args.debug:
            env["JAVA_TOOL_OPTIONS"] = "-Ddebug=true"
        argv = ["bash", str(self.inst / "start-server.sh"), f"-cachedir={self.cache}", "-servername", SERVER_NAME,
                "-adminpassword", "pzr-own", "-nosteam", "-seed=pzr"]
        log = open(self.cache / "server.log", "wb")
        self.proc = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=log, stderr=subprocess.STDOUT, start_new_session=True, env=env)
        t0 = time.time()
        while time.time() - t0 < 240:
            time.sleep(1)
            if any(r.get("kind") == "start" for r in self.read_out()):
                return
            if self.proc.poll() is not None:
                break
        raise RuntimeError("server did not start")

    def stop_server(self):
        if self.proc and self.proc.poll() is None:
            try:
                self.proc.stdin.write(b"quit\n")
                self.proc.stdin.flush()
                self.proc.wait(40)
            except Exception:  # noqa: BLE001
                pass
        if self.proc and self.proc.poll() is None:
            os.killpg(self.proc.pid, signal.SIGTERM)
            try:
                self.proc.wait(20)
            except subprocess.TimeoutExpired:
                os.killpg(self.proc.pid, signal.SIGKILL)

    def read_out(self):
        p = self.cache / "Lua" / "pzr_own_out.txt"
        if not p.exists():
            return []
        rows = []
        for line in p.read_text(errors="replace").splitlines():
            try:
                rows.append(json.loads(line))
            except ValueError:
                pass
        return rows

    # ------------------------------------------------------------------ commands
    def lua(self, text, wait=30):
        """Run a Lua block in the server; returns the list of its out lines."""
        self.cmd_n += 1
        cid = f"c{self.cmd_n}"
        p = self.cache / "Lua" / "pzr_own_cmd.txt"
        with open(p, "a") as f:
            f.write(f"--@@ {cid}\nlocal emit = ...\n{text}\n")
        t0 = time.time()
        while time.time() - t0 < wait:
            rows = self.read_out()
            if any(r.get("kind") == "done" and r.get("id") == cid for r in rows):
                return [r["text"] for r in rows if r.get("id") == cid and r.get("kind") == "out"] + \
                       ["ERR " + r["text"] for r in rows if r.get("id") == cid and r.get("kind") == "err"]
            time.sleep(0.3)
        raise RuntimeError(f"server command {cid} did not finish")

    def world_rows(self, since_ms):
        return [r for r in self.read_out() if r.get("kind") == "world" and r["ms"] >= since_ms]

    # ------------------------------------------------------------------ bots
    def add_bot(self, user, **kw):
        b = Bot("127.0.0.1", self.args.port, user, "pw" + user, forename=user, surname="Own", keep_packets=0, **kw)
        b.connect(240)
        ok = b.wait_for_world(240)
        self.event("bot_in_world", user=user, ok=ok, pos=(round(b.x, 2), round(b.y, 2)), online_id=b.online_id)
        self.bots.append(b)
        return b

    def event(self, kind, **kw):
        rec = {"kind": kind, "t": round(time.time(), 3), **kw}
        self.events.write(json.dumps(rec) + "\n")
        self.events.flush()
        print(json.dumps(rec)[:300], flush=True)

    @staticmethod
    def counts(bot):
        return {PKT.get(k, str(k)): v for k, v in sorted(bot.counts.items()) if k in PKT}

    @staticmethod
    def diff(a, b):
        return {k: b[k] - a.get(k, 0) for k in b if b[k] - a.get(k, 0)}

    def spawn(self, x, y, n=1, z=0):
        return self.lua(f"for k=1,{n} do addZombiesInOutfit({x},{y},{z},1,'Generic01',0,false,false,false,false,false,false,1.0) end "
                        "emit('spawned')")

    def close(self):
        for b in self.bots:
            try:
                b.close()
            except Exception:  # noqa: BLE001
                pass
        self.stop_server()
        self.events.close()
        shutil.copy(self.cache / "Lua" / "pzr_own_out.txt", self.out / "world.jsonl") if (self.cache / "Lua" / "pzr_own_out.txt").exists() else None
        shutil.copy(self.cache / "server.log", self.out / "server.log")
        if not self.args.keep_scratch:
            shutil.rmtree(self.cache, ignore_errors=True)


# ---------------------------------------------------------------------- phases
def phase_zombies(run):
    a = run.bots[0] if run.bots else run.add_bot("botA")
    px, py = int(a.x), int(a.y)
    c0 = run.counts(a)
    t0 = int(time.time() * 1000)
    for k in range(8):
        ang = k / 8 * 2 * math.pi
        run.spawn(px + round(8 * math.cos(ang)), py + round(8 * math.sin(ang)))
    run.event("spawned_ring", n=8, around=(px, py))
    time.sleep(60)
    rows = run.world_rows(t0)
    last = rows[-1] if rows else {}
    first_seen = {}
    track = {}
    for r in rows:
        for z in r["zombies"]:
            tr = track.setdefault(z["id"], {"x0": z["x"], "y0": z["y"], "maxd": 0.0, "owners": []})
            tr["maxd"] = max(tr["maxd"], math.hypot(z["x"] - tr["x0"], z["y"] - tr["y0"]))
            if not tr["owners"] or tr["owners"][-1] != z["owner"]:
                tr["owners"].append(z["owner"])
    run.event("zombies_result", zombies=len(track), tracks={str(k): v for k, v in track.items()}, packets_in=run.diff(c0, run.counts(a)),
              last_remote=[z["remote"] for z in last.get("zombies", [])])


def phase_two(run):
    a = run.bots[0] if run.bots else run.add_bot("botA")
    b = run.add_bot("botB")
    x0, y0 = int(a.x), int(a.y)
    b.walk_to(x0 + 60, y0)
    ok = b.walk_to_and_wait(x0 + 60, y0, timeout=90)
    run.event("bot_b_moved", ok=ok, a=(a.x, a.y), b=(b.x, b.y))
    time.sleep(8)
    ca, cb = run.counts(a), run.counts(b)
    t0 = int(time.time() * 1000)
    offsets = [8, 20, 30, 40, 52]
    for off in offsets:
        run.spawn(x0 + off, y0 + 3)
    time.sleep(40)
    rows = run.world_rows(t0)
    final = {}
    hist = {}
    for r in rows:
        for z in r["zombies"]:
            hist.setdefault(z["id"], []).append((r["ms"] - t0, z["owner"]))
    owners = {}
    for zid, lst in hist.items():
        seq = []
        for ms, o in lst:
            if not seq or seq[-1][1] != o:
                seq.append((ms, o))
        owners[str(zid)] = seq
    pos = {str(z["id"]): (round(z["x"], 1), round(z["y"], 1)) for z in rows[-1]["zombies"]} if rows else {}
    run.event("two_result", offsets=offsets, a_pos=(round(a.x, 1), round(a.y, 1)), b_pos=(round(b.x, 1), round(b.y, 1)), zombie_pos=pos,
              owners=owners, a_packets=run.diff(ca, run.counts(a)), b_packets=run.diff(cb, run.counts(b)))
    # hand-over: B walks west to x0+22, past the middle
    b.walk_to(x0 + 22, y0)
    b.walk_to_and_wait(x0 + 22, y0, timeout=40)
    t1 = int(time.time() * 1000)
    time.sleep(25)
    rows = run.world_rows(t1)
    hist = {}
    for r in rows:
        for z in r["zombies"]:
            hist.setdefault(z["id"], []).append((r["ms"] - t1, z["owner"]))
    seqs = {}
    for zid, lst in hist.items():
        seq = []
        for ms, o in lst:
            if not seq or seq[-1][1] != o:
                seq.append((ms, o))
        seqs[str(zid)] = seq
    run.event("handover_result", b_pos=(round(b.x, 1), round(b.y, 1)), owners=seqs)


def phase_player(run):
    a = run.bots[0] if run.bots else run.add_bot("botA")
    x0, y0 = a.x, a.y
    t_all = int(time.time() * 1000)

    def server_pos(wait=3.0):
        time.sleep(wait)
        rows = run.world_rows(t_all)
        for p in rows[-1]["players"]:
            if p["name"] == a.user:
                return round(p["x"], 2), round(p["y"], 2)

    run.event("player_start", client=(round(a.x, 2), round(a.y, 2)), server=server_pos())
    for dx, dy, label in [(15, 0, "jump15"), (60, 0, "jump60"), (150, 0, "jump150"), (400, 0, "jump400"), (-400, 0, "back")]:
        a._set_position(a.x + dx, a.y + dy, a.z)
        run.event("player_jump", label=label, client=(round(a.x, 2), round(a.y, 2)), server=server_pos(4.0))
    # position of the bot is far from its start; run at 8 tiles per second for 10 s from where it is
    a.walk_speed = 8.0
    sx, sy = a.x, a.y
    a.walk_to(sx + 80, sy)
    t_s = time.time()
    time.sleep(10)
    run.event("player_fast", client=(round(a.x, 2), round(a.y, 2)), server=server_pos(1.0), seconds=round(time.time() - t_s, 1),
              start=(round(sx, 2), round(sy, 2)))
    a.stand()
    a.walk_speed = 1.6


def phase_health(run):
    import packets as P
    a = run.bots[0] if run.bots else run.add_bot("botA")
    got = []
    orig = a._handle

    def tap(t, body):
        if t in (169, 167, 168):
            got.append((time.time(), t, bytes(body)))
        return orig(t, body)
    a._handle = tap
    time.sleep(2.5)
    c0 = run.counts(a)
    t_set = time.time()
    out = run.lua("local p = getOnlinePlayers():get(0) local bd = p:getBodyDamage() emit('before ' .. bd:getOverallBodyHealth()) "
                  "local part = bd:getBodyParts():get(0) part:AddDamage(30) bd:Update() emit('after ' .. bd:getOverallBodyHealth()) "
                  "emit('part0 ' .. part:getHealth())")
    run.event("health_set", out=out)
    time.sleep(8)
    vals = []
    for ts, t, body in got:
        if t == 169:
            d, _ = P.decode_body("s2c", 169, body)
            vals.append((round(ts - t_set, 2), [round(x, 2) for x in d["body_part_health"]][:3]) if d and "body_part_health" in d else (round(ts - t_set, 2), "undecoded", len(body)))
    rows = run.world_rows(int(time.time() * 1000) - 5000)
    run.event("health_result", server_hp=[p["hp"] for r in rows for p in r["players"]][-3:], body_health_values=vals[:3] + vals[-4:],
              packets_in=run.diff(c0, run.counts(a)))
    a._handle = orig


def phase_items(run):
    a = run.bots[0] if run.bots else run.add_bot("botA")
    x, y, z = int(a.x), int(a.y), int(a.z)
    c0 = run.counts(a)
    out = run.lua(f"local sq = getCell():getGridSquare({x + 2},{y},{z}) if sq then local it = sq:AddWorldInventoryItem('Base.Axe', 0.5, 0.5, 0) "
                  "emit('added ' .. tostring(it)) else emit('no square') end")
    time.sleep(4)
    c1 = run.counts(a)
    run.event("item_added", out=out, packets_in=run.diff(c0, c1))
    run.spawn(x + 6, y)
    run.spawn(x - 6, y)
    time.sleep(8)
    c2 = run.counts(a)
    out = run.lua("local zl = getCell():getZombieList() local z1 = zl:get(0) emit('removing ' .. z1:getOnlineID()) z1:removeFromWorld() "
                  "z1:removeFromSquare() emit('size ' .. getCell():getZombieList():size())")
    time.sleep(6)
    c3 = run.counts(a)
    run.event("zombie_removed", out=out, packets_in=run.diff(c2, c3))
    out = run.lua("local zl = getCell():getZombieList() local z1 = zl:get(0) emit('killing ' .. z1:getOnlineID()) z1:setHealth(0) z1:Kill(nil) "
                  "emit('dead ' .. tostring(z1:isDead()))")
    time.sleep(6)
    run.event("zombie_killed", out=out, packets_in=run.diff(c3, run.counts(a)))


def phase_fields(run):
    a = run.bots[0] if run.bots else run.add_bot("botA")
    run.spawn(int(a.x) + 5, int(a.y))
    time.sleep(3)
    out = run.lua("local zl = getCell():getZombieList() local z = zl:get(zl:size()-1) local n = getNumClassFields(z) emit('nfields ' .. tostring(n)) "
                  "for i = 0, n - 1 do local f = getClassField(z, i) local s = tostring(f) if s:lower():find('owner') or s:lower():find('auth') or s:find('lastChange') then emit(s) end end "
                  "local m = getNumClassFunctions(z) emit('nfuncs ' .. tostring(m)) for i = 0, m - 1 do local s = tostring(getClassFunction(z, i)) if s:lower():find('owner') or s:lower():find('remote') then emit(s) end end")
    run.event("zombie_fields", out=out)


def phase_range(run):
    a = run.bots[0] if run.bots else run.add_bot("botA")
    x0, y0 = int(a.x), int(a.y)
    t0 = int(time.time() * 1000)
    dists = [20, 26, 30, 34, 38, 42, 46, 50]
    for i, d in enumerate(dists):
        run.spawn(x0 + d, y0 - 14 + 4 * i)
    time.sleep(25)
    rows = run.world_rows(t0)
    last = rows[-1]
    res = []
    for z in sorted(last["zombies"], key=lambda z: z["x"]):
        res.append((round(math.hypot(z["x"] - last["players"][0]["x"], z["y"] - last["players"][0]["y"]), 1), z["owner"], z["remote"]))
    run.event("range_result", bot=(round(a.x, 1), round(a.y, 1)), zombies=res)


def phase_range2(run):
    """Boundary of ownership: zombies at x offsets 46..54 (axis) and on the diagonal, one bot standing."""
    a = run.bots[0] if run.bots else run.add_bot("botA")
    x0, y0 = int(a.x), int(a.y)
    t0 = int(time.time() * 1000)
    axis = [46, 47, 48, 49, 50, 51, 52, 53]
    for i, d in enumerate(axis):
        run.spawn(x0 + d, y0 - 12 + 3 * i)
    diag = [30, 32, 34, 36, 38, 40]
    for i, d in enumerate(diag):
        run.spawn(x0 - d, y0 - d)
    time.sleep(25)
    last = run.world_rows(t0)[-1]
    p = last["players"][0]
    res = [(round(z["x"] - p["x"], 1), round(z["y"] - p["y"], 1), z["owner"]) for z in sorted(last["zombies"], key=lambda z: z["x"])]
    run.event("range2_result", bot=(round(p["x"], 1), round(p["y"], 1)), zombies=res)


PHASES = {"range2": phase_range2, "range": phase_range, "fields": phase_fields, "zombies": phase_zombies, "two": phase_two, "player": phase_player, "health": phase_health, "items": phase_items}


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("phases", nargs="+", choices=sorted(PHASES))
    ap.add_argument("--debug", action="store_true", help="server in debug mode (the mod reads zombie owners)")
    ap.add_argument("--port", type=int, default=17301)
    ap.add_argument("--ini", action="append", default=[], metavar="KEY=VALUE")
    ap.add_argument("--keep-scratch", action="store_true")
    args = ap.parse_args(argv)
    run = Run(args)
    try:
        run.start_server()
        run.event("server_up", run_id=run.run_id, debug=args.debug)
        for ph in args.phases:
            run.event("phase", name=ph)
            PHASES[ph](run)
    finally:
        run.close()
    print("results:", run.out)


if __name__ == "__main__":
    main(sys.argv[1:])
