#!/usr/bin/env python3
"""Vehicle synchronisation measurements on the stock dedicated server with protocol bots (spec writer research for spec/protocol/sync-vehicles.md).

    python3 tools/oracle/mp_vehicles_run.py [--port 27680] [--debug] PHASE [PHASE ...]      phases: explore drive commands tow

Starts one scratch server behind the logging proxy (tools/oracle/mp_run.py) and runs the phases with two or three bots. Every packet
the bots receive (types 58-97 and 160-166 and the Lua command packet 198) is written, as hex, to
.local/golden/multiplayer/vehicles/<run id>.taps.jsonl, every packet a bot sends to <run id>.sent.jsonl; events (JSON lines) to
<run id>.jsonl. The capture of the run is .local/captures/net-<run id>. The phases:
  explore   a vehicle is added next to two bots; what the server sends about it (69, 70, 84-86) and how often, with nobody in it
  drive     enter, start the engine, authorization of the driver, physics packets sent by the bot and their relay, exit
  commands  the Lua client commands of module 'vehicle' (headlights, horn, lightbar, key, hotwire, repair, ...) and the 70 flags they cause
  tow       attach and detach a trailer (73, 74, 75), the collision notice (77), remove (76) when a bot walks away
Second and third runs (one server for vehicles, animals and corpses; port range 27680-27699):
  setup cmds drive2 tow2 range hits chopper animals corpses
  setup/cmds   two cars (a trailer) are spawned, the driver sends the 33 `vehicle` commands; server-side part changes; flags per command are read from the taps
  drive2/tow2  authority after the engine start, 40 physics packets, an 80 tile jump, collide notice, passenger packets 78 to 80, towing, late joiner
  range/hits   the 64 tile relevance boundary, 68 requests from far away, vehicle hits 164 and 165, eat body 97
  chopper      the console command chopper and the 88 packets
  animals      eight animals, a distance ladder 40 to 64 tiles, 168 hens (150 per packet), request 61, event 63, tracks 65, kill (64), admin commands animal add and remove, late joiner
  corpses      a zombie and a player killed on the server
Never touches ~/Zomboid. Python 3.11+, standard library only.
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
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "ownership"))
import packets as P  # noqa: E402
from mp_run import MpRun  # noqa: E402
from net_run import lua_vals  # noqa: E402

OUT_DIR = ROOT / ".local" / "golden" / "multiplayer" / "vehicles"
WATCH = set(range(58, 98)) | {22, 24, 53, 160, 161, 162, 163, 164, 165, 166, 198, 100, 129, 131, 132, 133}
V_ENTER, V_EXIT, V_PHYS_R, V_PHYS_U = 81, 82, 71, 72


def emit(run, kind, **kw):
    rec = {"kind": kind, "t": round(time.time(), 3), **kw}
    run.out_file.write(json.dumps(rec) + "\n")
    run.out_file.flush()
    print(json.dumps(rec, default=str)[:300], flush=True)


def dump_taps(run, path):
    with open(path, "w") as f:
        for user, rows in run.taps.items():
            for ts, t, body in rows:
                if t in WATCH:
                    f.write(json.dumps({"user": user, "t": round(ts, 4), "type": t, "hex": body.hex()}) + "\n")


def instrument_sends(run, bot, log):
    orig = bot.link.game

    def logged(type_id, body, rel, chan, _orig=orig, _log=log, _user=bot.user):
        _log.append({"user": _user, "t": round(time.time(), 4), "type": type_id, "hex": bytes(body).hex()})
        return _orig(type_id, body, rel, chan)
    bot.link.game = logged


def physics_body(vehicle_id, time_ms, x, y, z, speed_kmh, force=0.0, quat=(0.0, 0.0, 0.0, 1.0), vel=(0.0, 0.0, 0.0), wheels=4):
    b = struct.pack(">hqf", vehicle_id, time_ms, force) + struct.pack(">3f4f3f", x, y, z, *quat, *vel)
    b += struct.pack(">ffBh", 0.0, 0.0, 1, wheels)             # engine speed, throttle, transmission (neutral = 1), wheel count
    b += struct.pack(">ffff", 0.0, 0.0, 0.0, 0.3) * wheels
    b += struct.pack(">f", speed_kmh)
    return b


def lua_one(run, text, wait=30):
    out = run.lua(text, wait=wait)
    emit(run, "lua", text=text[:140], out=out)
    return lua_vals(out), out


def server_ms(bot_taps):
    """Estimate of the server clock in ms from the last time-sync reply (type 100) a bot received."""
    for ts, t, body in reversed(bot_taps):
        if t == 100 and len(body) >= 16:
            server_ns = struct.unpack(">q", body[8:16])[0]
            if server_ns:
                return lambda now, _s=server_ns, _t=ts: _s // 1_000_000 + int((now - _t) * 1000)
    return None


def spawn(run, script, dx, dy, bot):
    return lua_one(run, f"local sq = getCell():getGridSquare({int(bot.x) + dx},{int(bot.y) + dy},0) "
                   f"local v = addVehicleDebug('{script}', IsoDirections.N, nil, sq) "
                   "if v then emit('vid=' .. v:getId() .. ' x=' .. v:getX() .. ' y=' .. v:getY()) else emit('vid=none') end")


def vstate(run, vid):
    return lua_one(run, f"local v = getVehicleById({vid}) if not v then emit('gone=1') return end local d = v:getDriver() "
                   "emit('driver=' .. (d and d:getUsername() or 'none') .. ' engine=' .. tostring(v:isEngineRunning()) .. ' x=' .. string.format('%.3f', v:getX()) "
                   ".. ' y=' .. string.format('%.3f', v:getY()) .. ' z=' .. string.format('%.3f', v:getZ()) .. ' speed=' .. string.format('%.2f', v:getCurrentSpeedKmHour()))")[0]


def counts(run, user, t0, t1=None):
    t1 = t1 or time.time()
    out = {}
    for ts, t, _ in run.taps[user]:
        if t0 <= ts < t1 and t in WATCH and t not in (100,):
            out[t] = out.get(t, 0) + 1
    return dict(sorted(out.items()))


def gaps(run, user, t0, t1, tp):
    ts = [x[0] for x in run.taps[user] if t0 <= x[0] < t1 and x[1] == tp]
    g = sorted(b - a for a, b in zip(ts, ts[1:]))
    return {"n": len(ts), "median": round(g[len(g) // 2], 3) if g else None, "min": round(g[0], 3) if g else None, "max": round(g[-1], 3) if g else None}


# ------------------------------------------------------------------------------------------------ phases
def phase_explore(run, st):
    a = run.bot("ann")
    b = run.bot("bob")
    st["a"], st["b"] = a, b
    for bot, name in ((a, "ann"), (b, "bob")):
        bot.online_id = int(lua_one(run, f"local ps = getOnlinePlayers() for i=0,ps:size()-1 do if ps:get(i):getUsername()=='{name}' then emit('id='..ps:get(i):getOnlineID()) end end")[0]["id"])
    emit(run, "ids", ann=a.online_id, bob=b.online_id, ann_pos=(a.x, a.y), bob_pos=(b.x, b.y))
    b._set_position(a.x + 3, a.y + 3, a.z)
    time.sleep(2)
    t0 = time.time()
    v, _ = spawn(run, "Base.CarNormal", 4, 0, a)
    st["vid"] = int(v["vid"])
    emit(run, "spawned", vid=st["vid"], x=v.get("x"), y=v.get("y"))
    time.sleep(25)
    t1 = time.time()
    for u in ("ann", "bob"):
        emit(run, "explore_counts", user=u, counts=counts(run, u, t0, t1), g70=gaps(run, u, t0, t1, 70), g69=gaps(run, u, t0, t1, 69))
    emit(run, "state0", state=vstate(run, st["vid"]))
    # a second vehicle spawned after the bots are in: does a late 69 come
    t2 = time.time()
    v2, _ = spawn(run, "Base.CarNormal", 7, 2, a)
    st["vid2"] = int(v2["vid"])
    time.sleep(6)
    emit(run, "spawn2", vid2=st["vid2"], counts_ann=counts(run, "ann", t2), counts_bob=counts(run, "bob", t2))


def phase_drive(run, st):
    a, b, vid = st["a"], st["b"], st["vid"]
    sent = st.setdefault("sent", [])
    instrument_sends(run, a, sent)
    instrument_sends(run, b, sent)
    # key-less start: hotwire it from the server so the engine can start
    lua_one(run, f"local v = getVehicleById({vid}) v:cheatHotwire(true, false) emit('hotwired=1')")
    t0 = time.time()
    run.send(a, V_ENTER, {"vehicle": vid, "player": 0, "seat": 0})
    time.sleep(2)
    emit(run, "enter", state=vstate(run, vid), counts_ann=counts(run, "ann", t0), counts_bob=counts(run, "bob", t0))
    # start engine (client command module vehicle)
    t1 = time.time()
    a.send_command("vehicle", "startEngine", {})
    for _ in range(12):
        time.sleep(1)
        s = vstate(run, vid)
        if s.get("engine") == "true":
            break
    emit(run, "engine", state=s, counts_ann=counts(run, "ann", t1), counts_bob=counts(run, "bob", t1))
    time.sleep(3)
    emit(run, "after_engine_idle", counts_ann=counts(run, "ann", time.time() - 3), counts_bob=counts(run, "bob", time.time() - 3))
    # physics from the driver
    clock = server_ms(run.taps["ann"])
    emit(run, "clock", have=bool(clock))
    x0, y0 = float(s["x"]), float(s["y"])
    t2 = time.time()
    n = 0
    while time.time() - t2 < 8:
        now = time.time()
        k = n
        n += 1
        body = physics_body(vid, clock(now) if clock else int(now * 1000), x0 + 0.1 * k, y0, 0.0, 10.0, vel=(0.5, 0.0, 0.0))
        run.send(a, V_PHYS_U if k % 4 else V_PHYS_R, body)
        time.sleep(0.15)
    time.sleep(1.5)
    emit(run, "phys_sent", n=n, state=vstate(run, vid), expect_x=x0 + 0.1 * (n - 1))
    emit(run, "phys_relay_bob", counts=counts(run, "bob", t2), g72=gaps(run, "bob", t2, time.time(), 72), g71=gaps(run, "bob", t2, time.time(), 71),
         g70=gaps(run, "bob", t2, time.time(), 70))
    # a packet with a stale time and one from a non-driver
    t3 = time.time()
    run.send(a, V_PHYS_U, physics_body(vid, (clock(time.time()) if clock else 0) - 5000, x0 + 5, y0, 0.0, 10.0))
    time.sleep(1)
    run.send(b, V_PHYS_U, physics_body(vid, (clock(time.time()) if clock else 0), x0 + 9, y0, 0.0, 10.0))
    time.sleep(1.5)
    emit(run, "phys_rejects", state=vstate(run, vid), expect_unchanged_x=x0 + 0.1 * (n - 1), bob_got=counts(run, "bob", t3))
    # bob enters seat 1, then switch seat, then exit
    b._set_position(a.x + 3, a.y + 3, a.z)
    t4 = time.time()
    run.send(b, V_ENTER, {"vehicle": vid, "player": 0, "seat": 1})
    time.sleep(2)
    emit(run, "bob_seat1", state=vstate(run, vid), counts_ann=counts(run, "ann", t4), counts_bob=counts(run, "bob", t4))
    t5 = time.time()
    run.send(a, V_EXIT, {"vehicle": vid, "player": 0, "seat": 0})
    time.sleep(2.5)
    emit(run, "ann_exit", state=vstate(run, vid), counts_ann=counts(run, "ann", t5), counts_bob=counts(run, "bob", t5))
    run.send(b, 83, struct.pack(">hhii", vid, 0, 1, 0))
    time.sleep(2)
    emit(run, "bob_switch_seat", state=vstate(run, vid))
    run.send(b, V_EXIT, {"vehicle": vid, "player": 0, "seat": 0})
    time.sleep(2)
    emit(run, "bob_exit", state=vstate(run, vid))
    emit(run, "anticheat_log", lines=run.server_log_lines("Anti-cheat")[:12])


def phase_commands(run, st):
    a, b, vid = st["a"], st["b"], st["vid"]
    a._set_position(float(st.get("ax", a.x)), float(st.get("ay", a.y)), a.z)
    time.sleep(1)
    run.send(a, V_ENTER, {"vehicle": vid, "player": 0, "seat": 0})
    time.sleep(1.5)
    cmds = [
        ("setHeadlightsOn", {"on": True}), ("setHeadlightsOn", {"on": False}), ("setStoplightsOn", {"on": True}),
        ("onHorn", {"state": "start"}), ("onHorn", {"state": "stop"}), ("onBackSignal", {"state": "start"}), ("onBackSignal", {"state": "stop"}),
        ("setLightbarLightsMode", {"mode": 1}), ("setLightbarSirenMode", {"mode": 1}), ("setTrunkLocked", {"locked": True}),
        ("toggleHeater", {"on": True, "temp": 30.0}),
        ("putKeyOnDoor", {"vehicle": vid, "key": 1}), ("removeKeyFromDoor", {"vehicle": vid}),
        ("setBloodIntensity", {"vehicle": vid, "id": "Front", "intensity": 0.5}),
        ("setHSV", {"vehicle": vid, "h": 0.2, "s": 0.5, "v": 0.7}), ("setSkinIndex", {"vehicle": vid, "index": 1}),
        ("setRust", {"vehicle": vid, "rust": 0.5}), ("setAlarmed", {"vehicle": vid, "alarmed": True}),
        ("repairPart", {"vehicle": vid, "part": "Engine"}), ("setPartCondition", {"vehicle": vid, "part": "Engine", "condition": 50}),
        ("damageWindow", {"vehicle": vid, "part": "WindowFrontLeft", "amount": 100}), ("crash", {"vehicle": vid, "amount": 20.0, "front": True}),
        ("damageObjects", {"vehicle": vid, "damage": 5.0}), ("getKey", {"vehicle": vid}), ("repair", {"vehicle": vid}),
        ("cheatHotwire", {"vehicle": vid, "hotwired": True, "broken": False}),
    ]
    for name, args in cmds:
        t0 = time.time()
        a.send_command("vehicle", name, args)
        time.sleep(1.6)
        emit(run, "cmd", name=name, args=args, bob=counts(run, "bob", t0), ann=counts(run, "ann", t0), state=vstate(run, vid))
    run.send(a, V_EXIT, {"vehicle": vid, "player": 0, "seat": 0})


def phase_tow(run, st):
    a, b, vid, vid2 = st["a"], st["b"], st["vid"], st["vid2"]
    v3, _ = spawn(run, "Base.Trailer", 3, 6, a)
    tid = int(v3["vid"])
    time.sleep(4)
    emit(run, "trailer", vid=tid)
    t0 = time.time()
    a.send_command("vehicle", "attachTrailer", {"vehicleA": vid, "vehicleB": tid, "attachmentA": "trailer", "attachmentB": "trailer"})
    time.sleep(3)
    emit(run, "attach", ann=counts(run, "ann", t0), bob=counts(run, "bob", t0), state=vstate(run, vid))
    t1 = time.time()
    a.send_command("vehicle", "detachTrailer", {"vehicle": vid})
    time.sleep(3)
    emit(run, "detach", ann=counts(run, "ann", t1), bob=counts(run, "bob", t1))
    # collision notice (77) from a bot that is not authorised and one that is
    t2 = time.time()
    run.send(a, 77, struct.pack(">hhB", vid2, a.online_id, 1))
    time.sleep(2)
    emit(run, "collide", ann=counts(run, "ann", t2), bob=counts(run, "bob", t2), state=vstate(run, vid2))
    # vehicle request (68): ask for a full update and a position update
    t3 = time.time()
    run.send(a, 68, struct.pack(">hhh", 1, vid2, 1))
    time.sleep(2)
    emit(run, "request_full", ann=counts(run, "ann", t3))
    # bob walks away: 76 remove
    t4 = time.time()
    b._set_position(b.x + 90, b.y, b.z)
    time.sleep(8)
    emit(run, "far", bob=counts(run, "bob", t4))
    b._set_position(a.x + 3, a.y + 3, a.z)
    time.sleep(8)
    emit(run, "back", bob=counts(run, "bob", t4))



# ------------------------------------------------------------------------------------------------ second run: setup, commands, towing, range, hits, animals, corpses
from net_run import spawn_zombie_at, zombie_state  # noqa: E402
import packets_second as PS  # noqa: E402


def lua_id(run, text, key="vid"):
    v, _ = lua_one(run, text)
    return v.get(key)


def online_id_of(run, name):
    v, _ = lua_one(run, f"local ps = getOnlinePlayers() for i=0,ps:size()-1 do if ps:get(i):getUsername()=='{name}' then emit('id='..ps:get(i):getOnlineID()) end end")
    return int(v["id"])


def phase_setup(run, st):
    a = run.bot("ann")
    b = run.bot("bob")
    st["a"], st["b"] = a, b
    a.online_id, b.online_id = online_id_of(run, "ann"), online_id_of(run, "bob")
    st["aid"], st["bid"] = a.online_id, b.online_id
    st["ax"], st["ay"] = a.x, a.y
    b._set_position(a.x + 3, a.y + 3, a.z)
    time.sleep(2)
    emit(run, "ids", ann=a.online_id, bob=b.online_id, pos=(a.x, a.y))
    instrument_sends(run, a, st.setdefault("sent", []))
    instrument_sends(run, b, st["sent"])
    v, _ = spawn(run, "Base.CarNormal", 4, 0, a)
    t, _ = spawn(run, "Base.Trailer", 4, 6, a)
    time.sleep(3)
    vs = lua_one(run, "for id = 0, 600 do local v = getVehicleById(id) if v then emit(string.format('v=%d x=%.1f y=%.1f s=%s', id, v:getX(), v:getY(), v:getScriptName())) end end")[1]
    def near(script, x, y):
        best = None
        for line in vs:
            m = dict(tok.split("=", 1) for tok in line.split() if "=" in tok)
            if m.get("s") == script:
                dd = abs(float(m["x"]) - x) + abs(float(m["y"]) - y)
                if best is None or dd < best[0]:
                    best = (dd, int(m["v"]))
        return best[1] if best else -1
    st["vid"] = near("Base.CarNormal", int(a.x) + 4, int(a.y))
    st["tid"] = near("Base.Trailer", int(a.x) + 4, int(a.y) + 6)
    emit(run, "vehicles", car=st["vid"], trailer=st["tid"])
    lua_one(run, f"local v = getVehicleById({st['vid']}) v:cheatHotwire(true, false) emit('ok=1')")


def phase_cmds(run, st):
    a, b, vid = st["a"], st["b"], st["vid"]
    run.send(a, V_ENTER, {"vehicle": vid, "player": 0, "seat": 0})
    time.sleep(2)
    emit(run, "entered", state=vstate(run, vid))
    # physics while the server is the authority (engine off): must be ignored
    clock = server_ms(run.taps["ann"])
    s0 = vstate(run, vid)
    run.send(a, V_PHYS_U, physics_body(vid, clock(time.time()) if clock else 0, float(s0["x"]) + 3, float(s0["y"]), 0.0, 5.0))
    time.sleep(1.5)
    emit(run, "phys_engine_off", before=s0, after=vstate(run, vid))
    cmds = [("setHeadlightsOn", {"on": True}), ("setHeadlightsOn", {"on": False}), ("setStoplightsOn", {"on": True}), ("setStoplightsOn", {"on": False}),
            ("onHorn", {"state": "start"}), ("onHorn", {"state": "stop"}), ("onBackSignal", {"state": "start"}), ("onBackSignal", {"state": "stop"}),
            ("setTrunkLocked", {"locked": True}), ("toggleHeater", {"on": True, "temp": 30.0}), ("putKeyOnDoor", {"vehicle": vid, "key": 1}),
            ("removeKeyFromDoor", {"vehicle": vid}), ("setBloodIntensity", {"vehicle": vid, "id": "Front", "intensity": 0.5}),
            ("setHSV", {"vehicle": vid, "h": 0.2, "s": 0.5, "v": 0.7}), ("setSkinIndex", {"vehicle": vid, "index": 1}),
            ("setRust", {"vehicle": vid, "rust": 0.5}), ("setAlarmed", {"vehicle": vid, "alarmed": True}), ("repairPart", {"vehicle": vid, "part": "Engine"}),
            ("setPartCondition", {"vehicle": vid, "part": "Engine", "condition": 50}),
            ("damageWindow", {"vehicle": vid, "part": "WindowFrontLeft", "amount": 100}), ("crash", {"vehicle": vid, "amount": 20.0, "front": True}),
            ("damageObjects", {"vehicle": vid, "damage": 5.0}), ("getKey", {"vehicle": vid}), ("repair", {"vehicle": vid}),
            ("cheatHotwire", {"vehicle": vid, "hotwired": True, "broken": False}), ("configHeadlight", {"vehicle": vid, "part": "HeadlightLeft", "dir": 1}),
            ("setContainerContentAmount", {"vehicle": vid, "part": "GasTank", "amount": 10.0}), ("setLightbarLightsMode", {"mode": 1}),
            ("setLightbarSirenMode", {"mode": 1}), ("startEngine", {}), ("removeKeyFromIgnition", {})]
    st["cmd_windows"] = []
    for name, args in cmds:
        t0 = time.time()
        a.send_command("vehicle", name, args)
        time.sleep(2.0 if name != "startEngine" else 6.0)
        st["cmd_windows"].append((name, t0, time.time()))
        emit(run, "cmd", name=name, args=args, t0=t0, t1=time.time(), bob=counts(run, "bob", t0), state=vstate(run, vid))
    # server-side window and door state changes (what the timed actions do on the server)
    for label, code in (("door_open", "local p = v:getPartById('DoorFrontLeft') p:getDoor():setOpen(true) v:transmitPartDoor(p)"),
                        ("door_lock", "local p = v:getPartById('DoorFrontRight') p:getDoor():setLocked(true) v:transmitPartDoor(p)"),
                        ("window_open", "local p = v:getPartById('WindowFrontLeft') p:getWindow():setOpen(true) v:transmitPartWindow(p)"),
                        ("part_item", "local p = v:getPartById('Battery') p:setInventoryItem(nil) v:transmitPartItem(p)"),
                        ("part_condition", "local p = v:getPartById('Muffler') p:setCondition(33) v:transmitPartCondition(p)"),
                        ("part_moddata", "local p = v:getPartById('GasTank') p:setContainerContentAmount(12) v:transmitPartModData(p)")):
        t0 = time.time()
        lua_one(run, f"local v = getVehicleById({vid}) {code} emit('done=1')")
        time.sleep(1.8)
        st["cmd_windows"].append((label, t0, time.time()))
        emit(run, "server_change", label=label, t0=t0, t1=time.time(), bob=counts(run, "bob", t0))


def phase_drive2(run, st):
    """Authorisation moves with the driver; the engine is running after startEngine; physics from the driver, then exit."""
    a, b, vid = st["a"], st["b"], st["vid"]
    s = vstate(run, vid)
    emit(run, "drive_state", state=s)
    clock = server_ms(run.taps["ann"])
    x0, y0 = float(s["x"]), float(s["y"])
    t2 = time.time()
    for k in range(40):
        run.send(a, V_PHYS_U if k % 4 else V_PHYS_R, physics_body(vid, clock(time.time()) if clock else 0, x0 + 0.1 * k, y0, 0.0, 12.0))
        time.sleep(0.15)
    emit(run, "drive_phys", t0=t2, state=vstate(run, vid), expect_x=x0 + 3.9)
    # a jump: 80 tiles in one packet (vehicle speed check)
    t3 = time.time()
    run.send(a, V_PHYS_U, physics_body(vid, clock(time.time()) if clock else 0, x0 + 80, y0, 0.0, 12.0))
    time.sleep(2)
    emit(run, "drive_jump", t0=t3, state=vstate(run, vid), log=run.server_log_lines("Anti-cheat")[-4:])
    run.send(a, V_PHYS_U, physics_body(vid, clock(time.time()) if clock else 0, x0 + 4, y0, 0.0, 12.0))
    # collide notice from the driver then the clear notice
    t4 = time.time()
    run.send(a, 77, struct.pack(">hhB", vid, a.online_id, 1))
    time.sleep(2)
    emit(run, "collide_on", t0=t4, bob=counts(run, "bob", t4))
    t5 = time.time()
    run.send(a, 77, struct.pack(">hhB", vid, a.online_id, 0))
    time.sleep(2)
    emit(run, "collide_off", t0=t5, bob=counts(run, "bob", t5))
    # passenger position (78) and a passenger request (79 -> 80 to the driver)
    t6 = time.time()
    run.send(b, V_ENTER, {"vehicle": vid, "player": 0, "seat": 1})
    time.sleep(2)
    run.send(a, 78, struct.pack(">hi", vid, 0) + struct.pack(">h", 6) + b"inside")
    time.sleep(1)
    run.send(b, 79, struct.pack(">iiiq", 0, int(b.x) // 8, int(b.y) // 8, 12345))
    time.sleep(2)
    emit(run, "passenger", t0=t6, ann=counts(run, "ann", t6), bob=counts(run, "bob", t6))
    run.send(b, V_EXIT, {"vehicle": vid, "player": 0, "seat": 1})
    time.sleep(1)
    t7 = time.time()
    run.send(a, V_EXIT, {"vehicle": vid, "player": 0, "seat": 0})
    time.sleep(3)
    emit(run, "exit", t0=t7, state=vstate(run, vid), ann=counts(run, "ann", t7), bob=counts(run, "bob", t7))


def phase_tow2(run, st):
    a, vid, tid = st["a"], st["vid"], st["tid"]
    s = vstate(run, vid)
    for attempt, (aa, bb) in enumerate((("trailer", "trailer"), ("trailer", "trailerfront"))):
        t0 = time.time()
        a.send_command("vehicle", "attachTrailer", {"vehicleA": vid, "vehicleB": tid, "attachmentA": aa, "attachmentB": bb})
        time.sleep(3)
        tow, _ = lua_one(run, f"local v = getVehicleById({vid}) local t = v:getVehicleTowing() emit('towing=' .. (t and t:getId() or -1))")
        emit(run, "attach", attempt=attempt, attachments=[aa, bb], t0=t0, ann=counts(run, "ann", t0), bob=counts(run, "bob", t0), towing=tow)
        if tow.get("towing") not in (None, "-1"):
            break
    t1 = time.time()
    a.send_command("vehicle", "detachTrailer", {"vehicle": vid})
    time.sleep(3)
    emit(run, "detach", t0=t1, ann=counts(run, "ann", t1), bob=counts(run, "bob", t1))
    # late joiner sees the towing state (75) at entry: the taps of a third bot
    t2 = time.time()
    a.send_command("vehicle", "attachTrailer", {"vehicleA": vid, "vehicleB": tid, "attachmentA": "trailer", "attachmentB": "trailer"})
    time.sleep(3)
    c = run.bot("cyd", request_chunks=False)
    time.sleep(4)
    emit(run, "late_joiner", types=sorted({t for _, t, _ in run.taps["cyd"] if 58 <= t <= 97 or t == 198}), counts=counts(run, "cyd", t2))
    c.close()


def phase_range(run, st):
    a, b, vid = st["a"], st["b"], st["vid"]
    s = vstate(run, vid)
    vx, vy = float(s["x"]), float(s["y"])
    rows = []
    for dx in (40, 56, 60, 63, 64, 65, 66, 70, 90):
        b._set_position(vx + dx, vy, 0.0)
        b.send_player_update()
        time.sleep(1.0)
        t0 = time.time()
        time.sleep(6.5)
        n = sum(1 for ts, t, body in run.taps["bob"] if ts >= t0 and t == 70 and struct.unpack(">h", body[:2])[0] == vid)
        rows.append({"dx": dx, "updates_for_car": n})
        emit(run, "range_row", dx=dx, n=n)
    # request a relevance check for the car from far away (flag 16384) and for the trailer (flag 1: full update)
    t1 = time.time()
    run.send(b, 68, struct.pack(">hhh", 1, vid, 16384))
    time.sleep(2)
    emit(run, "far_request_16384", t0=t1, bob=counts(run, "bob", t1))
    t2 = time.time()
    run.send(b, 68, struct.pack(">hhh", 1, vid, 1))
    time.sleep(2)
    emit(run, "far_request_full", t0=t2, bob=counts(run, "bob", t2))
    b._set_position(a.x + 3, a.y + 3, a.z)
    b.send_player_update()
    time.sleep(2)
    t3 = time.time()
    run.send(b, 68, struct.pack(">hhh", 1, vid, 2))
    time.sleep(2)
    emit(run, "near_request_pos", t0=t3, bob=counts(run, "bob", t3))


def phase_hits(run, st):
    a, b, vid = st["a"], st["b"], st["vid"]
    zid = spawn_zombie_at(run, int(a.x) + 2, int(a.y) + 8)
    s = vstate(run, vid)
    a._set_position(float(s["x"]) - 2, float(s["y"]), a.z)
    time.sleep(2)
    run.send(a, V_ENTER, {"vehicle": vid, "player": 0, "seat": 0})
    time.sleep(2)
    emit(run, "hits_driver", state=vstate(run, vid))
    emit(run, "zombie", zid=zid, state=zombie_state(run, zid) if zid is not None else None)
    att = PS.base_attacker if hasattr(PS, "base_attacker") else None
    from net_run import base_attacker, zombie_part  # noqa: E402
    fall = {"x": 0.0, "y": 0.0, "z": 0, "direction": 0.0}
    dmg = {"force": 1.0, "dir_x": 1.0, "dir_y": 0.0, "hit_head": 0, "hit_legs": 0, "ignore_damage": 0, "remove_knife": 0, "damage": 0.0,
           "from_behind": 0, "stagger_back": 0, "knocked_down": 0}
    if zid is not None:
        t0 = time.time()
        run.send(a, 164, {"driver": base_attacker(a.online_id, 1), "vehicle": vid, "target": zombie_part(zid), "target_is_zombie": 1, "damage": dmg, "fall": fall})
        time.sleep(2.5)
        emit(run, "veh_hit_zombie", t0=t0, state=zombie_state(run, zid), bob=counts(run, "bob", t0), ann=counts(run, "ann", t0))
    t1 = time.time()
    hp0 = lua_one(run, "local ps = getOnlinePlayers() for i=0,ps:size()-1 do if ps:get(i):getUsername()=='bob' then emit(string.format('hp=%.3f', ps:get(i):getBodyDamage():getOverallBodyHealth())) end end")[0]
    run.send(a, 165, {"driver": base_attacker(a.online_id, 1), "vehicle": vid, "target": base_attacker(b.online_id, 1), "target_is_zombie": 0, "damage": dmg, "fall": fall})
    time.sleep(2.5)
    hp1 = lua_one(run, "local ps = getOnlinePlayers() for i=0,ps:size()-1 do if ps:get(i):getUsername()=='bob' then emit(string.format('hp=%.3f', ps:get(i):getBodyDamage():getOverallBodyHealth())) end end")[0]
    emit(run, "veh_hit_player", t0=t1, hp_before=hp0, hp_after=hp1, bob=counts(run, "bob", t1), ann=counts(run, "ann", t1), log=run.server_log_lines("Anti-cheat")[-3:])
    # also once from a non-driver (bob): rejected by the driver check
    t1b = time.time()
    run.send(b, 165, {"driver": base_attacker(b.online_id, 1), "vehicle": vid, "target": base_attacker(a.online_id, 1), "target_is_zombie": 0, "damage": dmg, "fall": fall})
    time.sleep(2)
    emit(run, "veh_hit_nondriver", t0=t1b, log=run.server_log_lines("Anti-cheat")[-3:], ann=counts(run, "ann", t1b))
    run.send(a, V_EXIT, {"vehicle": vid, "player": 0, "seat": 0})
    # EatBody (97): a zombie id, kind 0 (stop eating), and kind 2 (eating player bob)
    if zid is not None:
        t2 = time.time()
        run.send(a, 97, struct.pack(">hB", zid, 0))
        time.sleep(1.5)
        emit(run, "eat_stop", t0=t2, bob=counts(run, "bob", t2), ann=counts(run, "ann", t2))
        t3 = time.time()
        run.send(a, 97, struct.pack(">hB", zid, 2) + struct.pack(">?ffh", False, 1.0, 2.0, b.online_id))
        time.sleep(1.5)
        emit(run, "eat_player", t0=t3, bob=counts(run, "bob", t3), ann=counts(run, "ann", t3))


def phase_chopper(run, st):
    t0 = time.time()
    out = run.console("chopper", wait=3.0)
    emit(run, "chopper_console", lines=out[-6:])
    time.sleep(12)
    emit(run, "chopper_taps", ann=counts(run, "ann", t0), g88=gaps(run, "ann", t0, time.time(), 88))
    out = run.console("chopper", wait=2.0)


HEN_AT = "local d = AnimalDefinitions.getDef('{kind}') local br = d:getBreeds():get({breed}) local a = addAnimal(getCell(), {x}, {y}, 0, '{kind}', br) a:addToWorld()"


def phase_animals(run, st):
    a, b = st["a"], st["b"]
    ax, ay = int(a.x), int(a.y)
    t0 = time.time()
    ids = {}
    placements = [("cow", 6, -6, "near_cow"), ("ewe", 25, -10, "mid_sheep"), ("sow", -10, 20, "mid_pig")]
    for kind, dx, dy, label in placements:
        out, _ = lua_one(run, HEN_AT.format(kind=kind, breed=0, x=ax + dx, y=ay + dy) + " a:getBehavior():setBlockMovement(true) emit('id=' .. a:getOnlineID() .. ' x=' .. a:getX() .. ' y=' .. a:getY())")
        ids[label] = {"id": int(out["id"]), "x": float(out["x"]), "y": float(out["y"]), "dx": dx, "dy": dy}
    # distance ladder with sheep (frozen): Chebyshev distance from ann
    for d in (40, 52, 56, 58, 59, 61, 62, 64):
        out, _ = lua_one(run, HEN_AT.format(kind="ewe", breed=0, x=ax + d, y=ay + 1) + " a:getBehavior():setBlockMovement(true) emit('id=' .. a:getOnlineID() .. ' x=' .. a:getX() .. ' y=' .. a:getY())")
        if "id" in out:
            ids[f"ladder_{d}"] = {"id": int(out["id"]), "x": float(out["x"]), "y": float(out["y"]), "dx": d, "dy": 1}
    emit(run, "animals_spawned", ids=ids, t0=t0)
    time.sleep(25)
    t1 = time.time()
    emit(run, "animals_counts", ann=counts(run, "ann", t0, t1), bob=counts(run, "bob", t0, t1))
    st["animal_ids"], st["animal_t0"], st["animal_t1"] = ids, t0, t1
    # milk and wool flags: set on the near cow, read what the 62 record carries
    lua_one(run, f"local a = getAnimal({ids['near_cow']['id']}) a:getData():setMilkQuantity(2.5) emit('milk=set')")
    lua_one(run, f"local a = getAnimal({ids['mid_sheep']['id']}) a:getData():setWoolQuantity(0.7, true) emit('wool=set')")
    time.sleep(6)
    # the client's request for a full animal (61 with ids): the near cow and the far ladder sheep
    t2 = time.time()
    req = [ids["near_cow"]["id"], ids["mid_sheep"]["id"]]
    run.send(a, 61, struct.pack(">i", 0) + struct.pack(">i", len(req)) + b"".join(struct.pack(">h", i) for i in req))
    time.sleep(3)
    emit(run, "animal_request", t0=t2, ann=counts(run, "ann", t2))
    # an event from the client (63, alerted) on the near cow, relayed to bob?
    t3 = time.time()
    run.send(a, 63, struct.pack(">Bhhfff", 0, ids["near_cow"]["id"], a.online_id, float(ids["near_cow"]["x"]), float(ids["near_cow"]["y"]), 0.0) + struct.pack(">h", 0) + struct.pack(">?", True))
    time.sleep(2)
    emit(run, "animal_event", t0=t3, ann=counts(run, "ann", t3), bob=counts(run, "bob", t3))
    # tracks request (65)
    t4 = time.time()
    run.send(a, 65, struct.pack(">h", 0))
    time.sleep(2)
    emit(run, "animal_tracks", t0=t4, ann=counts(run, "ann", t4))
    # kill the near cow on the server: 64 death and 131 corpse?
    t5 = time.time()
    lua_one(run, f"local a = getAnimal({ids['near_cow']['id']}) a:setHealth(0) emit('killed=1')")
    time.sleep(5)
    emit(run, "animal_killed", t0=t5, ann=counts(run, "ann", t5), bob=counts(run, "bob", t5))
    # remove the mid pig through the admin command; see the deleted list
    adm = run.admin_bot()
    st["adm"] = adm
    time.sleep(1)
    t6 = time.time()
    adm.send_command("animal", "remove", {"id": ids["mid_pig"]["id"]})
    time.sleep(4)
    emit(run, "animal_remove_cmd", t0=t6, ann=counts(run, "ann", t6), gone=lua_one(run, f"emit('exists=' .. tostring(getAnimal({ids['mid_pig']['id']}) ~= nil))")[0])
    t7 = time.time()
    adm.send_command("animal", "add", {"type": "hen", "breed": "rhodeisland", "x": ax + 4, "y": ay + 4, "z": 0, "skeleton": False})
    time.sleep(4)
    emit(run, "animal_add_cmd", t0=t7, ann=counts(run, "ann", t7))
    # a plain player (no capability) tries the same command
    t8 = time.time()
    a.send_command("animal", "add", {"type": "hen", "breed": "rhodeisland", "x": ax + 5, "y": ay + 4, "z": 0, "skeleton": False})
    time.sleep(3)
    emit(run, "animal_add_noperm", t0=t8, ann=counts(run, "ann", t8), log=run.server_log_lines("access level")[-2:])
    # late joiner while animals exist
    t9 = time.time()
    c = run.bot("dee", request_chunks=False)
    time.sleep(8)
    emit(run, "animal_late_joiner", t0=t9, dee=counts(run, "dee", t9))
    c.close()
    # 160 hens in a block: the per-packet limit
    t10 = time.time()
    lua_one(run, "for i = 0, 11 do for j = 0, 13 do " + HEN_AT.format(kind="hen", breed=0, x="(" + str(ax) + " - 8 + i)", y="(" + str(ay) + " + 12 + j)") + " a:getBehavior():setBlockMovement(true) end end emit('hens=168')")
    time.sleep(20)
    emit(run, "hens", t0=t10, ann=counts(run, "ann", t10))


def phase_corpses(run, st):
    a, b = st["a"], st["b"]
    # a zombie killed on the server, a player killed on the server
    zid = spawn_zombie_at(run, int(a.x) + 2, int(a.y) - 6)
    t0 = time.time()
    lua_one(run, f"local zl = getCell():getZombieList() for i = 0, zl:size() - 1 do local z = zl:get(i) if z:getOnlineID() == {zid} then z:setHealth(0) z:Kill(nil) end end emit('zk=1')")
    time.sleep(5)
    emit(run, "zombie_killed", t0=t0, ann=counts(run, "ann", t0), bob=counts(run, "bob", t0))
    t1 = time.time()
    out, _ = lua_one(run, "local ps = getOnlinePlayers() for i=0,ps:size()-1 do local p = ps:get(i) if p:getUsername()=='bob' then p:setHealth(0) p:Kill(nil) emit('killed=1') end end")
    time.sleep(8)
    emit(run, "player_killed", t0=t1, ann=counts(run, "ann", t1), bob=counts(run, "bob", t1))
    emit(run, "corpse_squares", out=lua_one(run, "local n = 0 for x = -10, 10 do for y = -10, 10 do local sq = getCell():getGridSquare(" + str(int(a.x)) + "+x, " + str(int(a.y)) + "+y, 0) if sq then local l = sq:getDeadBodys() n = n + l:size() end end end emit('bodies=' .. n)")[0])


PHASES = {"explore": phase_explore, "drive": phase_drive, "commands": phase_commands, "tow": phase_tow, "setup": phase_setup, "cmds": phase_cmds,
          "drive2": phase_drive2, "tow2": phase_tow2, "range": phase_range, "hits": phase_hits, "chopper": phase_chopper, "animals": phase_animals,
          "corpses": phase_corpses}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("phases", nargs="*", default=["explore", "drive"])
    ap.add_argument("--port", type=int, default=27680)
    ap.add_argument("--debug", action="store_true")
    ap.add_argument("--ini", action="append", default=[])
    args = ap.parse_args()
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    with MpRun(port=args.port, ini=args.ini, debug=args.debug, keep_scratch=True) as run:
        run.out_file = open(OUT_DIR / f"{run.run_id}.jsonl", "w")
        emit(run, "run", run_id=run.run_id, port=args.port, debug=args.debug, phases=args.phases)
        st = {}
        try:
            for ph in args.phases:
                try:
                    if "aid" in st:
                        st["a"].online_id, st["b"].online_id = st["aid"], st["bid"]       # a bot's own id is overwritten when another player joins
                    PHASES[ph](run, st)
                except Exception as e:  # noqa: BLE001
                    import traceback
                    emit(run, "phase_error", phase=ph, error=repr(e), tb=traceback.format_exc()[-1500:])
        finally:
            dump_taps(run, OUT_DIR / f"{run.run_id}.taps.jsonl")
            with open(OUT_DIR / f"{run.run_id}.sent.jsonl", "w") as f:
                for row in st.get("sent", []):
                    f.write(json.dumps(row) + "\n")
            emit(run, "server_log_tail", lines=run.server_log_lines("ehicle")[-30:])


if __name__ == "__main__":
    main()
