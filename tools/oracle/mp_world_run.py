#!/usr/bin/env python3
"""World, player-sync and Lua-channel experiments on the stock dedicated server (multiplayer research, written for this project;
specs: spec/protocol/sync-world.md, sync-player.md, lua-command-channel.md).

    python3 tools/oracle/mp_world_run.py [--port 27700] [--only PHASE,...] [--debug]

Starts a scratch stock server through tools/oracle/mp_run.py (debug off unless --debug) with three player bots (ann, bob near each other; cat
walked about 200 tiles away) and an admin bot, then runs the phases one after the other. Each phase sends client packets with the codecs of
tools/protocol/mp_codecs, provokes server packets through server-side Lua and console commands, and records what every bot received as one JSON
line in .local/golden/multiplayer/world/<run id>.jsonl (kind `rx`: per bot the packet counts and the decoded first packets of each type).
Phases: time, options, map, sounds, weather, fishing, debug, radio, player, lua, moddata, join. Never touches ~/Zomboid.
"""
import argparse
import json
import sys
import time
import traceback
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "ownership"))
from mp_run import MpRun  # noqa: E402
import packets as P  # noqa: E402
import mp_codecs  # noqa: E402,F401

OUT = ROOT / ".local" / "golden" / "multiplayer" / "world"
OUT.mkdir(parents=True, exist_ok=True)
NOISE = {13, 14, 39, 40, 41, 45, 46, 47, 48, 49, 51, 55, 61, 62, 70, 87, 106, 125, 129, 132, 167, 168, 169, 170, 171, 172, 191, 192, 197, 199,
         200, 215, 216, 205, 193, 244, 301, 136, 137, 131, 53, 99, 201, 75}
LUA_P = ("local function pl(n) local ps = getOnlinePlayers() for i = 0, ps:size() - 1 do local p = ps:get(i) "
         "if p:getUsername() == n then return p end end end ")


class Rec:
    def __init__(self, run_id):
        self.f = open(OUT / f"{run_id}.jsonl", "w")

    def __call__(self, kind, **kw):
        row = {"kind": kind, "t": round(time.time(), 3), **kw}
        self.f.write(json.dumps(row, default=str) + "\n")
        self.f.flush()
        print(json.dumps(row, default=str)[:420], flush=True)


def dec(direction, t, body):
    try:
        d, st = P.decode_body(direction, t, body)
        return d if st in ("full", "partial") else {"status": st, "hex": body.hex()[:100]}
    except Exception as e:  # noqa: BLE001
        return {"error": repr(e), "hex": body.hex()[:100]}


class World:
    def __init__(self, run, rec):
        self.run, self.rec = run, rec
        self.bots = {}
        self.ids = {}

    # ------------------------------------------------------------------ helpers
    def rx(self, label, t0, users=None, types=None, keep=2, include_noise=False):
        """Record, per bot, the packets received since t0 (types not in NOISE unless asked)."""
        out = {}
        for u in users or list(self.bots):
            rows = [(ts, t, b) for ts, t, b in self.run.taps[u] if ts >= t0 and (types is None or t in types) and (include_noise or types or t not in NOISE)]
            by = {}
            for ts, t, b in rows:
                by.setdefault(t, []).append((ts, b))
            out[u] = {str(t): {"n": len(v), "first": dec("s2c", t, v[0][1]), "len": len(v[0][1]), "dt": round(v[0][0] - t0, 2),
                               **({"all": [dec("s2c", t, x[1]) for x in v[:keep]]} if keep > 1 and len(v) > 1 else {})} for t, v in sorted(by.items())}
        self.rec("rx", label=label, got=out)
        return out

    def send(self, user, t, body):
        if isinstance(body, dict):
            body = P.encode_body("c2s", t, body)
        # unreliable sequenced types (118, 186, 14) are sent reliable: the bot link has no sequenced-send path
        rel, chan = (2, 0) if t in (14, 118, 186) else __import__("net_run").SENDING.get(t, (2, 0))
        self.bots[user].send_packet(t, body, reliability=rel, channel=chan)

    def fresh(self, name):
        """A new bot for a test that may get the sender kicked (permission and malformed-packet cases)."""
        self.bots[name] = self.run.bot(name)
        return name

    def pid(self, name):
        if name in self.ids:
            return self.ids[name]
        out = self.run.lua(LUA_P + f"local p = pl('{name}') if p then emit('id=' .. p:getOnlineID()) else emit('id=none') end")
        v = out[0].split("=")[1] if out else "none"
        self.ids[name] = None if v == "none" else int(v)
        return self.ids[name]

    def lua(self, text, label=None):
        out = self.run.lua(text)
        if label:
            self.rec("lua", label=label, out=out)
        return out

    def console(self, text, wait=2.0):
        out = self.run.console(text, wait=wait)
        self.rec("console", cmd=text, out=out[-8:])
        return out

    def step(self, label, fn, wait=2.5, users=None, types=None):
        t0 = time.time()
        try:
            fn()
        except Exception as e:  # noqa: BLE001
            self.rec("error", label=label, error=repr(e), tb=traceback.format_exc()[-400:])
        time.sleep(wait)
        return self.rx(label, t0, users=users, types=types)

    # ------------------------------------------------------------------ phases
    def pre_bots(self):
        """Before any player joins: world age with nobody online (PauseEmpty) and the server-side Lua events that fire at a join."""
        run = self.run
        self.lua("PzrJoinLog = {} for _, ev in ipairs({'OnNewGame','OnCreatePlayer','OnCreateLivingCharacter','OnClothingUpdated','OnEquipPrimary','OnSafehousesChanged',"
                 "'OnPlayerUpdate','OnWorldMessage','OnGameTimeLoaded','OnInitGlobalModData','SendCustomModData','OnAddMessage','OnChangeWeather','OnRainStart','OnRainStop'}) do "
                 "local e = Events[ev] if e then local seen = false e.Add(function(...) if ev ~= 'OnPlayerUpdate' or not seen then seen = true PzrJoinLog[#PzrJoinLog + 1] = ev .. '@' .. tostring(getTimestampMs()) end end) end end emit('hooked')", "hook join events")
        for i in range(3):
            self.lua("emit('age=' .. tostring(getGameTime():getWorldAgeHours()) .. ' tod=' .. tostring(getGameTime():getTimeOfDay()) .. ' ms=' .. tostring(getTimestampMs()))", f"empty server sample {i}")
            time.sleep(8)

    def phase_time(self):
        run = self.run
        # clock sync interval and time sync exchange
        t0 = time.time()
        for _ in range(3):
            self.send("ann", 100, {"client_time": time.time_ns(), "server_time": 0})
            time.sleep(0.5)
        self.rx("time sync x3 (ann)", t0, users=["ann"], types={100})
        time.sleep(32)
        ts = [ts for ts, t, b in run.taps["ann"] if t == 106 and ts >= t0]
        self.rec("clock", intervals=[round(b - a, 2) for a, b in zip(ts, ts[1:])], bodies=[dec("s2c", 106, b) for _, t, b in run.taps["ann"] if t == 106][-3:])
        self.lua("emit('mult=' .. tostring(getGameTime():getMultiplier()) .. ' tod=' .. tostring(getGameTime():getTimeOfDay()) .. ' nights=' .. tostring(getGameTime():getNightsSurvived()))", "multiplier before")
        self.step("console setTimeSpeed 5", lambda: self.console("setTimeSpeed 5"), types={101})
        self.lua("emit('mult=' .. tostring(getGameTime():getMultiplier()))", "multiplier after 5")
        self.step("console setTimeSpeed 1", lambda: self.console("setTimeSpeed 1"), types={101})
        self.step("client sends 101 (ann)", lambda: self.send("ann", 101, b"\x41\x20\x00\x00"), types={101})
        self.step("client sends 106 (ann)", lambda: self.send("ann", 106, b"\x00\x40\x00\x00\x00\x00\x00\x00\x09"), types={106})
        self.step("client sends 103/104 (ann)", lambda: (self.send("ann", 103, b""), self.send("ann", 104, b"")), types={103, 104})
        self.step("console save", lambda: self.console("save", wait=4), wait=3, types={103, 104})
        self.lua("emit('world age hours=' .. tostring(getGameTime():getWorldAgeHours()))", "world age")

    def phase_options(self):
        run = self.run
        out = self.lua("local o = getSandboxOptions() local n = o:getNumOptions() emit('n=' .. n) "
                       "for i = 0, math.min(n - 1, 5) do local op = o:getOptionByIndex(i) emit(op:asConfigOption():getName() .. '=' .. op:asConfigOption():getValueAsString()) end "
                       "emit('preset=' .. tostring(getWorld():getPreset())) emit('Alarm=' .. tostring(o:getOptionByName('Alarm'):getValue()))", "sandbox sample")
        # build the whole option list through Lua, in index order
        full = self.lua("local o = getSandboxOptions() local n = o:getNumOptions() local t = {} "
                        "for i = 0, n - 1 do local op = o:getOptionByIndex(i):asConfigOption() t[#t + 1] = op:getName() .. '\\t' .. op:getValueAsString() end "
                        "for i = 1, #t, 20 do emit(table.concat(t, '\\n', i, math.min(i + 19, #t))) end", "sandbox list")
        pairs = json.load(open(ROOT / ".local" / "golden" / "multiplayer" / "world" / "sandbox_cap12.json"))
        self.rec("sandbox", count=len(pairs), first=pairs[:5])
        body = {"magic": b"SAND".hex(), "world_version": 251, "sandbox_version": 6, "options": pairs, "preset": "Apocalypse"}
        changed = [[k, "3" if k == "Alarm" else v] for k, v in pairs]
        body2 = dict(body, options=changed)
        self.step("admin sends 107 with Alarm=3", lambda: self.send("admin", 107, body2), wait=3, types={107})
        self.lua("emit('Alarm after=' .. tostring(getSandboxOptions():getOptionByName('Alarm'):getValue()))", "alarm after admin 107")
        eve = self.fresh("eve1")
        self.step("eve (non-admin) sends 107 with Alarm=2", lambda: self.send(eve, 107, dict(body, options=[[k, "2" if k == "Alarm" else v] for k, v in pairs])),
                  wait=4, types={107})
        self.rec("eve1 state", kicked=bool(self.run.kicked(self.bots[eve])), reason=str(self.run.kicked(self.bots[eve])))
        self.lua("emit('Alarm after eve=' .. tostring(getSandboxOptions():getOptionByName('Alarm'):getValue()))", "alarm after eve 107")
        self.step("admin restores 107", lambda: self.send("admin", 107, body), wait=2, types={107})
        self.step("console reloadoptions", lambda: self.console("reloadoptions"), wait=3, types={114})
        self.step("console changeoption PVP", lambda: self.console("changeoption PauseEmpty true"), wait=3, types={114})
        self.step("console showoptions", lambda: self.console("showoptions", wait=3), wait=1)

    def phase_map(self):
        run = self.run
        ann, bob = self.pid("ann"), self.pid("bob")
        self.rec("ids", ann=ann, bob=bob, cat=self.pid("cat"), admin=self.pid("admin"))
        ts = [ts for ts, t, b in run.taps["bob"] if t == 118]
        self.rec("118 rate bob", n=len(ts), intervals=[round(b - a, 2) for a, b in zip(ts, ts[1:])][:20])
        self.step("ann requests full 118 for bob", lambda: self.send("ann", 118, {"ids": [bob, 999]}), types={118})
        sym = {"x": 10640.0, "y": 9400.0, "anchor_x": 0.5, "anchor_y": 0.5, "scale": 1.0, "rotation": 0.0, "rgba": [255, 0, 0, 255], "collide": 0,
               "flags": 0, "text": "hello", "translated": 0, "font": 0}
        add = {"sub": 3, "fonts": ["text-note"], "info": {"id": 0, "author": "ann", "flags": 1}, "type": 0, "symbol": sym}
        self.step("ann adds text symbol (everyone)", lambda: self.send("ann", 119, add), wait=3, types={119})
        rows = [(t, b) for ts, t, b in run.taps["bob"] if t == 119]
        sid = None
        if rows:
            d = dec("s2c", 119, rows[-1][1])
            sid = d.get("info", {}).get("id") if isinstance(d, dict) else None
        self.rec("symbol id", id=sid)
        if sid:
            mod = {"sub": 5, "fonts": ["text-note"], "id": sid, "symbol": dict(sym, text="changed", collide=1)}
            self.step("bob (not the author) modifies", lambda: self.send("bob", 119, mod), wait=2, types={119})
            self.step("ann modifies", lambda: self.send("ann", 119, mod), wait=2, types={119})
            self.step("ann changes sharing to faction", lambda: self.send("ann", 119, {"sub": 7, "id": sid, "info": {"id": sid, "author": "ann", "flags": 2}}), wait=2, types={119})
            self.step("bob removes (not the author)", lambda: self.send("bob", 119, {"sub": 4, "id": sid}), wait=2, types={119})
            self.step("ann sets private", lambda: self.send("ann", 119, {"sub": 6, "id": sid}), wait=2, types={119})
            self.step("ann adds again", lambda: self.send("ann", 119, add), wait=2, types={119})
            self.step("console removemapsymbolsforuser ann", lambda: self.console("removemapsymbolsforuser ann"), wait=2, types={119})

    def phase_sounds(self):
        ann, bob, cat = self.pid("ann"), self.pid("bob"), self.pid("cat")
        x, y = 10640.5, 9400.5
        ref = {"kind": 2, "id": ann}
        self.step("ann 177 play sound", lambda: self.send("ann", 177, {"object": ref, "name": "ZombieRipCloth", "flags": 0}), types={177})
        self.step("ann 177 loop+melee surface", lambda: self.send("ann", 177, {"object": ref, "name": "BaseballBatHit", "flags": 9, "surface": 1}), types={177})
        self.step("ann 177 object none", lambda: self.send("ann", 177, {"object": {"kind": 0, "id": 0}, "name": "ZombieRipCloth", "flags": 0}), types={177})
        self.step("ann 178 ranged weapon sound", lambda: self.send("ann", 178, {"name": "ShotgunShoot", "x": x, "y": y, "z": 0, "player": ann, "inside": 0.0, "room_size": 0.0}), types={178})
        e3 = self.fresh("eve179")
        self.step("eve 179 looped start (no weapon)", lambda: self.send(e3, 179, {"stop": 0, "player": self.pid(e3) or 0, "name": "M16Shoot", "x": x, "y": y, "z": 0, "inside": 0.0, "room_size": 0.0}), types={179})
        self.step("eve 179 looped stop", lambda: self.send(e3, 179, {"stop": 1, "player": self.pid(e3) or 0, "cancel_previous": 0}), types={179})
        ws = {"x": 10640, "y": 9400, "z": 0, "radius": 30, "volume": 20, "stress_humans": 0, "zombie_ignore_distance": 0.0, "stress_mod": 1.0,
              "source_is_zombie": 0, "repeating": 0, "stress_animals": 0, "stress_zombies": 1, "source_id": ann, "source_kind": 1}
        self.step("ann 180 world sound r30", lambda: self.send("ann", 180, ws), types={180})
        self.step("ann 180 world sound source=bob", lambda: self.send("ann", 180, dict(ws, source_id=bob)), types={180})
        self.step("ann 183 play world sound", lambda: self.send("ann", 183, {"x": 10640, "y": 9400, "z": 0, "name": "ChatRollDice", "index": -1}), types={183})
        self.step("ann 184 stop sound", lambda: self.send("ann", 184, {"trigger": 0, "object": ref, "name": "ZombieRipCloth"}), types={184})
        self.step("ann 217 fish splash", lambda: self.send("ann", 217, {"x": 10640, "y": 9400, "dx": 1.0, "dy": 0.5}), types={217})
        self.step("lua playServerSound", lambda: self.lua(LUA_P + "local p = pl('ann') playServerSound('ChatRollDice', p:getCurrentSquare()) emit('ok')"), types={183})
        self.step("lua addSound r50", lambda: self.lua(LUA_P + "local p = pl('ann') addSound(p, 10640, 9400, 0, 50, 50) emit('ok')"), types={180})
        self.step("lua sendPlaySound", lambda: self.lua(LUA_P + "local p = pl('ann') sendPlaySound('ZombieRipCloth', false, p) emit('ok')"), types={177})
        self.step("console gunshot", lambda: self.console("gunshot"), types={180, 178, 177, 183})
        self.step("admin sends 186 (statistics on)", lambda: self.send("admin", 186, b""), wait=8, users=["admin"], types={186})
        self.step("admin sends 186 (off)", lambda: self.send("admin", 186, b""), wait=1, users=["admin"], types={186})

    def phase_weather(self):
        for cmd in ("startrain", "stoprain", "startstorm", "thunder", "lightning", "stopweather"):
            self.step("console " + cmd, lambda c=cmd: self.console(c, wait=2), wait=2.5, types={188, 189, 190, 191, 192})
        self.step("admin sends 191 kind 5", lambda: self.send("admin", 191, {"kind": 5, "flag": 1}), wait=2, users=["admin", "ann"], types={191})
        eve = self.fresh("eve2")
        self.step("eve sends 191 kind 7 stop weather", lambda: self.send(eve, 191, {"kind": 7, "stop": 1, "trigger": 0, "generate": 0, "duration": 0.0,
                  "storm": 0, "tropical": 0, "blizzard": 0, "strength": 0.0, "front": 0}), wait=2, users=["admin", "ann"], types={191})
        self.step("admin sends 191 kind 7 generate", lambda: self.send("admin", 191, {"kind": 7, "stop": 0, "trigger": 0, "generate": 1, "duration": 0.0,
                  "storm": 0, "tropical": 0, "blizzard": 0, "strength": 0.5, "front": 0}), wait=3, users=["admin", "ann"], types={191})
        ts = [ts for ts, t, b in self.run.taps["ann"] if t == 191]
        self.rec("191 times", n=len(ts), gaps=[round(b - a, 1) for a, b in zip(ts, ts[1:])][:20])
        self.lua("local w = getWorld() emit('weather=' .. tostring(w:getWeather()))", "weather name")

    def phase_fishing(self):
        self.step("ann requests fishing data", lambda: self.send("ann", 218, b""), types={218}, users=["ann"])
        self.step("ann splash", lambda: self.send("ann", 217, {"x": 10641, "y": 9401, "dx": 0.0, "dy": 1.0}), types={217})

    def phase_debug(self):
        for t, body in ((289, {"command": 3, "cell_x": 35, "cell_y": 31}), (290, {"kind": 1, "epoch": 0}), (290, {"kind": 2}),
                        (291, {"kind": 0, "x": 10640, "y": 9400, "z": 0}), (299, {"x": 10640.0, "y": 9400.0, "z": 0.0, "type": 0, "name": "NoSuchStory"})):
            self.step(f"admin sends {t} {body}", lambda t=t, b=body: self.send("admin", t, b), wait=2, users=["admin"], types={289, 290, 291})
            nm = self.fresh(f"eve{t}")
            self.step(f"plain user sends {t}", lambda t=t, b=body, n=nm: self.send(n, t, b), wait=2.5, users=[nm], types={289, 290, 291})
            self.rec("plain user state", packet=t, kicked=str(self.run.kicked(self.bots[nm])))

    def phase_radio(self):
        ann = self.pid("ann")
        self.step("ann 294 radio data request", lambda: self.send("ann", 294, b""), types={294}, users=["ann"])
        self.step("ann 293 listens", lambda: self.send("ann", 293, {"channel": 91500, "listen": 1, "is_tv": 0}), wait=1.5)
        sig = {"x": 10640, "y": 9400, "channel": 91500, "message": "hello radio", "guid": None, "codes": None, "r": 1.0, "g": 1.0, "b": 1.0,
               "signal_strength": 100, "is_tv": 0}
        self.step("ann 292 wave signal", lambda: self.send("ann", 292, sig), wait=2.5, types={292})
        self.step("ann 297 routing", lambda: self.send("ann", 297, {"hear_all": 0, "size": 4, "radios": [[91500, 40, 10640, 9400]]}), wait=2, types={297})
        self.step("ann 295 device state (inventory, hand 1)", lambda: self.send("ann", 295, {"device": 0, "player": 0, "hand": 1, "state": 0, "on": 1}), wait=2, types={295})
        self.step("lua radio silence", lambda: self.lua("emit('silence=' .. tostring(ZomboidRadio.getInstance():isPostRadioSilence and 1 or 0))"), wait=1)

    def phase_player(self):
        ann, bob, cat = self.pid("ann"), self.pid("bob"), self.pid("cat")
        vis = None
        rows = [(t, b) for ts, t, b in self.run.taps["bob"] if t == 16]
        # a visual taken from what the server relayed for ann
        for t, b in rows:
            d = dec("s2c", 16, b)
            if isinstance(d, dict) and d.get("player") == ann:
                vis = d
        if vis is None:
            vis = json.load(open(ROOT / ".local" / "golden" / "multiplayer" / "world" / "visual_sample.json"))
        self.rec("visual of ann", vis=vis)
        self.step("bob sends 15 for ann", lambda: self.send("bob", 15, {"player": ann}), wait=2.5, users=["bob"], types={7, 16, 17, 18, 87, 170, 169})
        self.step("bob sends 15 for cat (far)", lambda: self.send("bob", 15, {"player": cat}), wait=2.5, users=["bob"], types={7, 16, 17, 18, 87, 170})
        # take the last 17 and 18 the server sent for ann (Lua syncVisuals), resend them as the owner
        self.lua(LUA_P + "local p = pl('ann') syncVisuals(p) emit('ok')")
        time.sleep(2)
        last17 = [dec("s2c", 17, b) for ts, t, b in self.run.taps["bob"] if t == 17][-1:]
        last18 = [dec("s2c", 18, b) for ts, t, b in self.run.taps["bob"] if t == 18][-1:]
        self.rec("sample 17/18", n17=len(last17), n18=len(last18))
        if last17:
            b17 = dict(last17[0], player=0)
            self.step("ann resends its own 17", lambda: self.send("ann", 17, b17), wait=2.5, types={17})
        if last18:
            b18 = dict(last18[0], player=0)
            self.step("ann resends its own 18", lambda: self.send("ann", 18, b18), wait=2.5, types={18})
        self.step("ann sends 17 (no items)", lambda: self.send("ann", 17, {"player": 0, "items": []}), wait=2.5, types={17})
        self.step("ann sends 26 variable", lambda: self.send("ann", 26, {"player": 0, "key": "pzrtest", "kind": 1, "value": 1}), wait=2.5, types={26})
        self.step("ann sends 26 variable again", lambda: self.send("ann", 26, {"player": 0, "key": "pzrtest", "kind": 2, "value": 0.5}), wait=2.5, types={26})
        self.lua("emit('synced')", "after 26")
        if vis:
            v = vis["visual"]
            v2 = json.loads(json.dumps(v))
            v2["skin_texture"] = 2
            self.step("ann sends 16 (skin 2)", lambda: self.send("ann", 16, {"player": 0, "visual": v2}), wait=2.5, types={16})
            self.send("ann", 16, {"player": 0, "visual": v})
        self.step("ann sends 209 perks", lambda: self.send("ann", 209, b"\x00" + (3).to_bytes(4, "big") + (4).to_bytes(4, "big") + (5).to_bytes(4, "big")), wait=2.5, types={209})
        self.step("ann sends 210 freqs", lambda: self.send("ann", 210, b"\x00" + (1).to_bytes(4, "big") + (91500).to_bytes(4, "big")), wait=2.5, types={210})
        self.step("ann sends 33 drop", lambda: self.send("ann", 33, {"player": 0, "x": 10640, "y": 9400, "z": 0, "flags": 3}), wait=2.5, types={19, 33})
        self.step("ann sends 38 hide bob", lambda: self.send("ann", 38, {"hidden": 1, "names": ["bob"]}), wait=2, types={38})
        self.step("ann sends 29/30/32 forage", lambda: (self.send("ann", 29, {"player": 0, "item_type": "Base.Stone", "amount": 10.0}),
                                                       self.send("ann", 30, {"player": 0, "focus": "Any"}), self.send("ann", 32, {"player": 0, "icon": "x"})), wait=2.5, types={31, 29, 30, 32})
        self.step("lua syncPlayerStats", lambda: self.lua(LUA_P + "local p = pl('ann') syncPlayerStats(p, 3) emit('ok')"), wait=2, types={27})
        self.step("lua syncPlayerStats all", lambda: self.lua(LUA_P + "local p = pl('ann') syncPlayerStats(p, 16777215) emit('ok')"), wait=2, types={27})
        self.step("lua addXpMultiplier", lambda: self.lua(LUA_P + "local p = pl('ann') addXpMultiplier(p, Perks.Fitness, 2.0, 0, 5) emit('ok')"), wait=2, types={20})
        self.step("lua AddXP", lambda: self.lua(LUA_P + "local p = pl('ann') p:getXp():AddXP(Perks.Woodwork, 30.0) emit('ok')"), wait=3, types={21, 172})
        self.step("lua syncVisuals/sendClothing", lambda: self.lua(LUA_P + "local p = pl('ann') syncVisuals(p) emit('ok')"), wait=2, types={16, 17, 18})
        self.step("lua attach item", lambda: self.lua(LUA_P + "local p = pl('ann') local it = p:getInventory():AddItem('Base.HuntingKnife') p:setAttachedItem('Knife in Back', it) emit('ok')"), wait=2.5, types={25})
        e14 = self.fresh("eve14")
        self.step("eve sends 14 (unreliable update)", lambda: self.send(e14, 14, {"player": 0, "pred_type": 0, "x": 10640.5, "y": 9400.5, "z": 0.0, "direction": 0.0,
                  "move_direction": 0.0, "speed": 0.0, "distance": 0, "flags": 0x4000, "variables": [[0, 0.01]], "disconnected": 0, "hit_vehicle": -1}), wait=2, types={13, 14})
        self.step("ann sends 187 scoreboard request", lambda: self.send("ann", 187, b""), wait=2, users=["ann"], types={187})
        self.step("console players", lambda: self.console("players"), wait=1)
        self.lua("local o = getServerOptions() emit('DisplayUserName=' .. tostring(o:getOption('DisplayUserName')) .. ' ShowFirstAndLastName=' .. tostring(o:getOption('ShowFirstAndLastName')) "
                 ".. ' SpeakColour=' .. tostring(o:getOption('SpeakColour')))", "name options")
        self.lua(LUA_P + "local p = pl('ann') emit('user=' .. p:getUsername() .. ' display=' .. tostring(p:getDisplayName()) .. ' forename=' .. p:getDescriptor():getForename() "
                 ".. ' tag=' .. tostring(p:getTagPrefix()) .. ' role=' .. tostring(p:getRole():getName()))", "names of ann")

    def phase_lua(self):
        run = self.run
        ann, bob = self.pid("ann"), self.pid("bob")
        self.lua("PzrCmdLog = PzrCmdLog or {} if not PzrCmdAdded then PzrCmdAdded = true "
                 "Events.OnClientCommand.Add(function(module, command, player, args) local s = '' if args then for k, v in pairs(args) do s = s .. tostring(k) .. '=' .. tostring(v) .. ';' end end "
                 "PzrCmdLog[#PzrCmdLog + 1] = 'CC ' .. tostring(module) .. '.' .. tostring(command) .. ' from=' .. tostring(player and player:getUsername()) .. ' args=' .. s .. ' nilargs=' .. tostring(args == nil) end) end emit('hooked')", "hook OnClientCommand")
        self.step("ann sendClientCommand pzr.hello", lambda: self._cc("ann", "pzrBot", "hello", {"n": 1.0, "s": "abc", "b": True}), wait=2)
        self.step("ann command with slot -1", lambda: self._cc("ann", "pzrBot", "slotm1", {"n": 2.0}, slot=-1), wait=2)
        self.step("ann command with slot 3 (no such player)", lambda: self._cc("ann", "pzrBot", "slot3", {"n": 2.0}, slot=3), wait=2)
        self.step("ann command no args", lambda: self._cc("ann", "pzrBot", "noargs", None), wait=2)
        self.step("ann command empty module", lambda: self._cc("ann", "", "x", {"a": 1.0}), wait=2)
        # server replies
        self.lua("sendServerCommand('pzrMod', 'all', {a = 1, s = 'x', b = true, t = {1, 2, 3}, [5] = 'five'}) emit('sent')", "broadcast")
        time.sleep(2)
        self.rx("broadcast sendServerCommand", time.time() - 3, types={198})
        self.step("to ann only", lambda: self.lua(LUA_P + "sendServerCommand(pl('ann'), 'pzrMod', 'one', {k = 'v'}) emit('sent')"), types={198})
        self.step("V variant", lambda: self.lua("sendServerCommandV('pzrMod', 'v', 'x', 1, 'name', 'bob', 'flag', true) emit('sent')"), types={198})
        self.step("empty table", lambda: self.lua("sendServerCommand('pzrMod', 'empty', {}) emit('sent')"), types={198})
        self.step("nil args", lambda: self.lua("sendServerCommand('pzrMod', 'nil', nil) emit('sent')"), types={198})
        self.step("value types", lambda: self.lua("local t = {f = function() end, n = 3.5, i = 7, neg = -1, big = 1e300, s = '', u = 'uni\\xc3\\xa9', "
                                                    "nested = {a = {b = {c = 1}}}, [1] = 'one', [2.5] = 'half', [true] = 'boolkey', bool = false, nilv = nil, p = getPlayer and 1 or 2} "
                                                    "sendServerCommand('pzrMod', 'types', t) emit('sent')"), types={198})
        self.step("item and direction values", lambda: self.lua(LUA_P + "local p = pl('ann') local it = instanceItem('Base.Axe') "
                                                                "sendServerCommand('pzrMod', 'objects', {item = it, dir = IsoDirections.NE, nested = {item2 = it}}) emit('sent')"), types={198})
        self.step("string 40000", lambda: self.lua("sendServerCommand('pzrMod', 'bigstr', {s = string.rep('a', 40000)}) emit('sent')"), types={198}, wait=3)
        self.step("string 70000", lambda: self.lua("sendServerCommand('pzrMod', 'hugestr', {s = string.rep('b', 70000)}) emit('sent')"), types={198}, wait=3)
        self.step("table 3000 entries", lambda: self.lua("local t = {} for i = 1, 3000 do t['key' .. i] = i end sendServerCommand('pzrMod', 'many', t) emit('sent')"), types={198}, wait=3)
        self.step("module empty", lambda: self.lua("sendServerCommand('', '', {a = 1}) emit('sent')"), types={198})
        self.step("module with unicode", lambda: self.lua("sendServerCommand('mod\\xc3\\xa9', 'cmd', {a = 1}) emit('sent')"), types={198})
        # relative variant through the global object systems is Java side only; check that the lua global does not exist
        self.lua("emit('sendServerCommandToRelevant=' .. tostring(sendServerCommandToRelevant))", "relevant variant exposed?")
        # ordering: three commands in one tick
        t0 = time.time()
        self.lua("for i = 1, 5 do sendServerCommand('pzrOrder', 'n', {i = i}) end emit('sent')", "five in a row")
        time.sleep(2)
        self.rec("order", seq=[dec("s2c", 198, b) for ts, t, b in run.taps["ann"] if t == 198 and ts >= t0])
        self.lua("emit('log=' .. table.concat(PzrCmdLog, ' | '))", "OnClientCommand log")

    def _cc(self, user, module, command, args, slot=0):
        body = P.Writer()
        body.i8(slot); body.utf(module); body.utf(command)
        if args is None:
            body.flag(0)
        else:
            body.flag(1)
            P.write_net_table(body, _to_table(args))
        self.run.send(self.bots[user], 198, bytes(body.b))

    def phase_moddata(self):
        run = self.run
        self.lua("local t = ModData.getOrCreate('pzrTagA') t.counter = 7 t.name = 'abc' t.sub = {x = 1, y = 2} t.flag = true t[1] = 'one' t.fn = function() end "
                 "emit('created ' .. tostring(ModData.exists('pzrTagA')))", "create global mod data")
        self.step("ModData.transmit(pzrTagA)", lambda: self.lua("ModData.transmit('pzrTagA') emit('sent')"), types={147}, wait=3)
        w = P.Writer(); w.utf("pzrTagA")
        self.step("ann 148 request pzrTagA", lambda: self.run.send(self.bots["ann"], 148, bytes(w.b)), types={147}, wait=2)
        w2 = P.Writer(); w2.utf("noSuchTag")
        self.step("ann 148 request missing tag", lambda: self.run.send(self.bots["ann"], 148, bytes(w2.b)), types={147}, wait=2)
        self.lua("PzrMdLog = PzrMdLog or {} if not PzrMdHook then PzrMdHook = true Events.OnReceiveGlobalModData.Add(function(tag, tbl) local n = 0 if type(tbl) == 'table' then for k, v in pairs(tbl) do n = n + 1 end end "
                 "PzrMdLog[#PzrMdLog + 1] = 'OnReceiveGlobalModData ' .. tostring(tag) .. ' n=' .. n end) "
                 "Events.SendCustomModData.Add(function() PzrMdLog[#PzrMdLog + 1] = 'SendCustomModData fired' end) end emit('hooked')", "hook mod data events")
        body = _lua_table_bytes({"fromClient": 5.0, "nested": {"a": "b"}})
        wtag = P.Writer(); wtag.utf("pzrTagFromClient"); wtag.flag(1)
        self.step("ann 147 transmit to server", lambda: self.run.send(self.bots["ann"], 147, bytes(wtag.b) + body), types={147}, wait=2)
        self.step("ann 208 get mod data", lambda: self.run.send(self.bots["ann"], 208, b""), types={147, 145, 199}, wait=2)
        self.lua(LUA_P + "local p = pl('ann') local sq = p:getCurrentSquare() sq:getModData().pzr = 'sqdata' sq:transmitModdata() emit('sent sq ' .. sq:getX() .. ',' .. sq:getY() .. ',' .. sq:getZ())",
                 "square transmit")
        time.sleep(2)
        self.rx("after square transmit", time.time() - 3, types={145})
        # client sends 145 for a square near it
        sqt = P.Writer(); sqt.i32(10640); sqt.i32(9400); sqt.i8(0)
        self.step("ann 145 square mod data", lambda: self.run.send(self.bots["ann"], 145, bytes(sqt.b) + _lua_table_bytes({"clientsq": "yes"})), types={145}, wait=2)
        self.lua(LUA_P + "local sq = getCell():getGridSquare(10640, 9400, 0) emit('sqdata=' .. tostring(sq and sq:getModData().clientsq))", "square mod data after client 145")
        self.lua("emit('log=' .. table.concat(PzrMdLog or {}, ' | '))", "mod data event log")

    def phase_empty(self):
        """Everybody leaves; sample the world age while nobody is online (PauseEmpty)."""
        for u, b in list(self.bots.items()):
            try:
                b.close()
            except Exception:  # noqa: BLE001
                pass
        time.sleep(40)
        for i in range(4):
            self.lua("emit('age=' .. tostring(getGameTime():getWorldAgeHours()) .. ' tod=' .. tostring(getGameTime():getTimeOfDay()) .. ' ms=' .. tostring(getTimestampMs()) .. ' players=' .. tostring(getOnlinePlayers():size()))", f"empty server sample after leave {i}")
            time.sleep(10)

    def phase_join(self):
        """Packet order at join: first receive time of each type for the bots, relative to the first packet."""
        for u in self.bots:
            rows = self.run.taps[u]
            if not rows:
                continue
            seen, order = set(), []
            t0 = rows[0][0]
            for ts, t, b in rows:
                if t not in seen:
                    seen.add(t)
                    order.append((t, round(ts - t0, 2)))
            self.rec("join order", user=u, order=order[:60])


def _to_table(d):
    """dict of str, float, bool and nested dict -> the codec's list of [key type, key, value type, value] rows."""
    rows = []
    for k, v in d.items():
        if isinstance(v, bool):
            rows.append([0, k, 3, int(v)])
        elif isinstance(v, (int, float)):
            rows.append([0, k, 1, float(v)])
        elif isinstance(v, str):
            rows.append([0, k, 0, v])
        else:
            rows.append([0, k, 2, _to_table(v)])
    return rows


def _lua_table_bytes(d):
    w = P.Writer()
    P.write_lua_table(w, _to_table(d))
    return bytes(w.b)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=27700)
    ap.add_argument("--only", default="")
    ap.add_argument("--debug", action="store_true")
    ap.add_argument("--ini", action="append", default=[])
    a = ap.parse_args()
    phases = [p for p in a.only.split(",") if p] or ["join", "map", "sounds", "player", "lua", "moddata", "empty"]
    with MpRun(port=a.port, ini=a.ini, debug=a.debug, keep_scratch=True) as run:
        rec = Rec(run.run_id)
        w = World(run, rec)
        if "pre" in phases or not a.only:
            w.pre_bots()
        w.bots["ann"] = run.bot("ann")
        w.rec("join events ann", out=run.lua("emit('log=' .. table.concat(PzrJoinLog or {}, ' | '))"))
        w.bots["bob"] = run.bot("bob")
        w.bots["admin"] = run.admin_bot()
        w.bots["cat"] = run.bot("cat")
        cat = w.bots["cat"]
        cat.walk_speed = 12.0
        cat.walk_to_and_wait(cat.x + 200, cat.y, timeout=90, radius=3.0)
        cat.stand()
        cat.walk_speed = 1.6
        time.sleep(3)
        rec("positions", ann=(w.bots["ann"].x, w.bots["ann"].y), bob=(w.bots["bob"].x, w.bots["bob"].y), cat=(cat.x, cat.y))
        for ph in phases:
            rec("phase", name=ph)
            try:
                getattr(w, "phase_" + ph)()
            except Exception as e:  # noqa: BLE001
                rec("error", phase=ph, error=repr(e), tb=traceback.format_exc()[-600:])
        rec("done")


if __name__ == "__main__":
    main()
