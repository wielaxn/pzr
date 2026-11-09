#!/usr/bin/env python3
"""Oracle run for the multiplayer "objects" research (items and world objects), written for this project.

One scratch stock server (tools/oracle/mp_run.py, port 27660 by default), three bots: `ann` (an ordinary player), `admin` (the admin account,
needed for packets that require the add-item capability) and `bob` (joins last, to see what a late joiner receives). The script provokes
server-side packets with server Lua (floor items, container updates, item field syncs, object syncs, mod data, object changes, sprites) and
sends client packets by hand (130, 134, 142, 143, 199, 205, 121, 122). Every packet of the types in KEEP that a bot receives is stored with its
time, direction, type and body (hex) in .local/golden/multiplayer/objects/<run id>.json, together with the step labels and the Lua output.
Nothing is committed. Usage:  python3 tools/oracle/mp_objects_run.py [port]
"""
import json
import struct
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
from mp_run import MpRun  # noqa: E402
import net_run  # noqa: E402

KEEP = set(range(120, 152)) | {94, 193, 194, 195, 196, 197, 199, 200, 201, 203, 204, 205, 207, 211, 212, 214, 215, 216, 219, 242, 243, 244, 300, 301, 302,
                              19, 144}
OUT_DIR = ROOT / ".local" / "golden" / "multiplayer" / "objects"
PL = net_run.LUA_PLAYER


def utf(s):
    b = s.encode()
    return struct.pack(">H", len(b)) + b


class Rec:
    def __init__(self, run):
        self.run, self.events = run, []

    def step(self, label, fn=None, wait=3.0, bots=("ann", "admin", "bob")):
        t0 = time.time()
        try:
            res = fn() if fn else None
        except Exception as e:  # noqa: BLE001
            res = 'EXC ' + repr(e)
        time.sleep(wait)
        got = {}
        for u in bots:
            if u in self.run.taps:
                got[u] = [(round(ts - t0, 3), t, body.hex()) for ts, t, body in self.run.since(u, t0) if t in KEEP]
        ev = {"label": label, "result": res, "packets": got}
        self.events.append(ev)
        summ = {u: sorted({t for _, t, _ in v}) for u, v in got.items()}
        print(f"[{label}] {res if res is None or len(str(res)) < 200 else str(res)[:200]} -> {summ}", flush=True)
        return res


def main(port=27660):
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    with MpRun(port, ini=["PublicName=pzr-objects"]) as run:
        rec = Rec(run)
        import atexit
        atexit.register(lambda: (OUT_DIR / f'partial-{run.run_id}.json').write_text(json.dumps(rec.events, indent=1)))
        ann = run.bot("ann")
        adm = run.admin_bot()
        adm._set_position(ann.x + 2, ann.y, ann.z)
        time.sleep(4)
        ids = run.lua(PL + "local a = pl('ann') local d = pl('admin') emit('ann=' .. a:getOnlineID() .. ' admin=' .. d:getOnlineID() .. "
                      "' sq=' .. a:getCurrentSquare():getX() .. ',' .. a:getCurrentSquare():getY() .. ',' .. a:getCurrentSquare():getZ())")
        print("ids", ids)
        vals = net_run.lua_vals(ids)
        ax, ay, az = [int(v) for v in vals["sq"].split(",")]
        ann_id, adm_id = int(vals["ann"]), int(vals["admin"])
        rec.events.append({"label": "ids", "result": ids})

        rec.step("object at 10713,9392 (the periodic 197)", lambda: run.lua(
            "local sq = getCell():getGridSquare(10713,9392,0) if not sq then emit('no square') return end local os = sq:getObjects() "
            "for i = 0, os:size() - 1 do local o = os:get(i) emit(i .. ' ' .. o:getObjectName() .. ' ' .. tostring(o:getSpriteName()) .. ' ' .. tostring(o:getClass())) end"), wait=1)
        # ---- floor items
        rec.step("floor item added by server", lambda: run.lua(
            f"local sq = getCell():getGridSquare({ax + 1},{ay},{az}) local it = sq:AddWorldInventoryItem('Base.Axe', 0.25, 0.5, 0) "
            "emit('axe=' .. it:getID() .. ' wo=' .. tostring(it:getWorldItem() ~= nil))"))
        rec.step("floor item removed by server", lambda: run.lua(
            f"local sq = getCell():getGridSquare({ax + 1},{ay},{az}) local wo = sq:getWorldObjects():get(0) sq:transmitRemoveItemFromSquare(wo) "
            "emit('removed')"))
        # ---- inventory container updates
        rec.step("container add/remove/replace", lambda: run.lua(
            PL + "local p = pl('ann') local inv = p:getInventory() local it = inv:AddItem('Base.Apple') sendAddItemToContainer(inv, it) "
            "local it2 = inv:AddItem('Base.Apple') sendAddItemToContainer(inv, it2) "
            "local rep = inv:AddItem('Base.Orange') sendReplaceItemInContainer(inv, it2, rep) "
            "inv:Remove(it2) sendRemoveItemFromContainer(inv, it) "
            "emit('apple=' .. it:getID() .. ' apple2=' .. it2:getID() .. ' orange=' .. rep:getID())"), wait=3)
        rec.step("item fields sync (server -> owner)", lambda: run.lua(
            PL + "local p = pl('ann') local inv = p:getInventory() local it = inv:AddItem('Base.Bag_DuffelBag') sendAddItemToContainer(inv, it) "
            "it:setName('pzr bag') it:setCustomName(true) it:setFavorite(true) it:getModData().pzr = 7 syncItemFields(p, it) emit('bag=' .. it:getID())"))
        rec.step("item stats (food)", lambda: run.lua(
            PL + "local p = pl('ann') local inv = p:getInventory() local it = inv:AddItem('Base.Steak') sendAddItemToContainer(inv, it) "
            "it:setCooked(true) sendItemStats(it) emit('steak=' .. it:getID())"))
        torch = []

        def torch_step():
            out = run.lua(PL + "local p = pl('ann') local inv = p:getInventory() local it = inv:AddItem('Base.HandTorch') sendAddItemToContainer(inv, it) "
                          "emit('torch=' .. it:getID())")
            torch.append(int(net_run.lua_vals(out).get("torch", "0")))
            return out
        rec.step("torch added", torch_step)
        alarm = []

        def alarm_step():
            out = run.lua(PL + "local p = pl('ann') local inv = p:getInventory() local it = inv:AddItem('Base.AlarmClock2') sendAddItemToContainer(inv, it) "
                          "it:setHour(7) it:setMinute(30) it:setAlarmSet(true) it:syncAlarmClock() emit('alarm=' .. it:getID())")
            alarm.append(int(net_run.lua_vals(out).get("alarm", "0")))
            return out
        rec.step("alarm clock set (server side sync)", alarm_step)
        rec.step("alarm clock stop ringing", lambda: run.lua(
            PL + f"local p = pl('ann') local it = p:getInventory():getItemWithID({alarm[0]}) it:syncStopRinging() emit('stopped')"))

        # ---- client packets: item activated (143), extended placement (142)
        ann_slot = 0
        rec.step("143 item activated (ann -> server)", lambda: net_run.NetRun.send(
            ann, 143, struct.pack(">hi?i", ann_slot, torch[0], True, 100)), wait=2)
        out = run.lua(f"local sq = getCell():getGridSquare({ax + 1},{ay},{az}) local it = sq:AddWorldInventoryItem('Base.MugWhite', 0.1, 0.1, 0) emit('mug=' .. it:getID())")
        mug = int(net_run.lua_vals(out).get("mug", "0"))
        rec.events.append({"label": "mug", "result": out})
        rec.step("142 extended placement (ann -> server)", lambda: net_run.NetRun.send(
            ann, 142, struct.pack(">iibi6f", ax + 1, ay, az, mug, 0.5, 0.5, 0.0, 0.0, 90.0, 0.0)), wait=2)

        # ---- find world objects around ann
        out = run.lua(
            PL + "local p = pl('ann') local sq0 = p:getCurrentSquare() local found = {} "
            f"for dx = -12, 12 do for dy = -12, 12 do local sq = getCell():getGridSquare({ax} + dx, {ay} + dy, {az}) if sq then local os = sq:getObjects() "
            "for i = 0, os:size() - 1 do local o = os:get(i) local n = o:getObjectName() "
            "if (n == 'Door' or n == 'Window' or n == 'Curtain' or n == 'LightSwitch' or n == 'Stove' or n == 'Thumpable' or n == 'Barricade') and not found[n] then "
            "found[n] = true emit(n .. '=' .. sq:getX() .. ',' .. sq:getY() .. ',' .. sq:getZ() .. ',' .. i) end end end end end "
            "emit('done')")
        rec.events.append({"label": "objects around", "result": out})
        print("objects:", out)
        objs = {}
        for line in out:
            if "=" in line and "," in line:
                k, v = line.split("=", 1)
                objs[k] = [int(x) for x in v.split(",")]
        gen_sq = (ax + 1, ay + 1, az)

        def sync_obj(kind):
            if kind not in objs:
                return f"no {kind}"
            x, y, z, i = objs[kind]
            return run.lua(f"local sq = getCell():getGridSquare({x},{y},{z}) local o = sq:getObjects():get({i}) o:sync() emit('synced ' .. o:getObjectName())")
        for kind in ("Door", "Window", "Curtain", "LightSwitch", "Stove", "Thumpable", "Barricade"):
            if kind in objs:
                rec.step(f"197 server sync of {kind}", lambda k=kind: sync_obj(k))
        # mod data / change / sprite on the first found object
        if objs:
            kind = sorted(objs)[0]
            x, y, z, i = objs[kind]
            ref = f"local sq = getCell():getGridSquare({x},{y},{z}) local o = sq:getObjects():get({i}) "
            rec.step("199 object mod data (server)", lambda: run.lua(ref + "o:getModData().pzrtest = 5 o:transmitModData() emit('md')"))
            rec.step("200 object change name (server)", lambda: run.lua(ref + "o:setName('pzrname') o:sendObjectChange(IsoObjectChange.NAME) emit('named')"))
            rec.step("200 object change sprite (server)", lambda: run.lua(ref + "o:sendObjectChange(IsoObjectChange.SPRITE) emit('sprited')"))
            rec.step("205 update item sprite (server)", lambda: run.lua(ref + "o:transmitUpdatedSpriteToClients() emit('spr')"))
            sid = run.lua(ref + "emit('sid=' .. o:getSprite():getID() .. ' name=' .. tostring(o:getSpriteName()))")
            sv = net_run.lua_vals(sid)
            if "sid" in sv:
                body = struct.pack(">i", int(sv["sid"])) + utf(sv.get("name", "")) + struct.pack(">iiiiB", x, y, z, i, 0)
                rec.step("205 update item sprite (admin -> server)", lambda: net_run.NetRun.send(adm, 205, body), wait=2)
            md = struct.pack(">Bhiib", 1, i, x, y, z) + b"\x01" + struct.pack(">i", 1) + b"\x00" + utf("pzrclient") + b"\x01" + struct.pack(">d", 9.0)
            rec.step("199 object mod data (ann -> server)", lambda: net_run.NetRun.send(ann, 199, md), wait=2)
        # new tile object by the server and by the admin (130)
        rec.step("tile object added by server (AddItemToMap path)", lambda: run.lua(
            f"local sq = getCell():getGridSquare({ax + 2},{ay + 2},{az}) local o = IsoObject.new(sq, 'location_community_school_01_6') sq:AddTileObject(o) "
            "o:transmitCompleteItemToClients() emit('added idx=' .. o:getObjectIndex())"))
        rec.step("130 add object to map (admin -> server)", lambda: net_run.NetRun.send(
            adm, 130, struct.pack(">fff", float(ax + 3), float(ay + 3), float(az)) + utf("location_community_school_01_7")), wait=3)
        # 139 sledgehammer destroy and 126 remove items (capability checks), 135 reply
        out2 = run.lua(f"local sq = getCell():getGridSquare({ax + 2},{ay + 2},{az}) local o = sq:getObjects() emit('n=' .. o:size())")
        n_obj = int(net_run.lua_vals(out2).get("n", "1"))
        rec.step("126 remove items from container (admin, unknown id)", lambda: net_run.NetRun.send(
            adm, 126, b"\x07" + struct.pack(">hhi", 0, 1, 999999)), wait=3)
        rec.step("151 hand weapon fields (server)", lambda: run.lua(
            PL + "local p = pl('ann') local inv = p:getInventory() local w = inv:AddItem('Base.BaseballBat') sendAddItemToContainer(inv, w) "
            "syncHandWeaponFields(p, w) emit('bat=' .. w:getID())"))
        rec.step("139 sledgehammer destroy (admin)", lambda: net_run.NetRun.send(
            adm, 139, struct.pack(">iibh", ax + 3, ay + 3, az, 0)), wait=3)
        # broken glass, fire
        rec.step("137 broken glass (client -> server)", lambda: net_run.NetRun.send(ann, 137, struct.pack(">iib", ax + 2, ay, az)), wait=2)
        rec.step("fire started by server", lambda: run.lua(
            f"local sq = getCell():getGridSquare({ax + 5},{ay},{az}) IsoFireManager.StartFire(getCell(), sq, true, 100) emit('fire')"), wait=3)
        rec.step("204 stop fire (ann -> server)", lambda: net_run.NetRun.send(ann, 204, b"\x00" + struct.pack(">fff", float(ax + 5), float(ay), float(az))), wait=2)
        # container request (134)
        out = run.lua(PL + "local p = pl('ann') local found for dx = -15, 15 do for dy = -15, 15 do local sq = getCell():getGridSquare("
                      f"{ax} + dx, {ay} + dy, {az}) if sq and not found then local os = sq:getObjects() for i = 0, os:size() - 1 do local o = os:get(i) "
                      "local c = o:getContainer() if c and not c:isExplored() then found = true emit('cont=' .. sq:getX() .. ',' .. sq:getY() .. ',' .. sq:getZ() .. ',' .. i "
                      "                      .. ' type=' .. c:getType()) break end end end end end emit('end')")
        rec.events.append({"label": "unexplored container", "result": out})
        for line in out:
            if line.startswith("cont="):
                cx, cy, cz, ci = [int(v) for v in line.split("=")[1].split()[0].split(",")]
                rec.step("134 request items for container", lambda: net_run.NetRun.send(
                    ann, 134, struct.pack(">hBiibhh", 0, 4, cx, cy, cz, ci, 0)), wait=3)
        # actions: 122 net timed action (sit on ground), 121 general action stop
        args = (struct.pack(">i", 2)
                + b"\x01" + utf("character") + b"\x08" + struct.pack(">hb", ann_id, 0)
                + b"\x01" + utf("bed") + b"\x1b")
        req = struct.pack(">BBh", 7, 1, ann_slot) + utf("ISSitOnGround") + utf("ISSitOnGround") + args
        rec.step("122 net timed action ISSitOnGround (ann)", lambda: net_run.NetRun.send(ann, 122, req), wait=3)
        rec.step("121 general action stop", lambda: net_run.NetRun.send(ann, 121, struct.pack(">BBh", 7, 0, ann_slot)), wait=2)
        bad = struct.pack(">BBh", 8, 1, ann_slot) + utf("ISNoSuchAction") + utf("ISNoSuchAction") + struct.pack(">i", 0)
        rec.step("122 unknown action class (ann)", lambda: net_run.NetRun.send(ann, 122, bad), wait=3)

        # client reports of object state (197 door / light switch), overlay (211), custom light (214), compost (207), iso region request (194)
        if "Door" in objs:
            dx, dy, dz, di = objs["Door"]
            body = struct.pack(">iiiBBB", dx, dy, dz, di, 1, 0) + bytes([1, 0, 0, 0, 0]) + struct.pack(">ih", 500, 0) + b"\x00"
            rec.step("197 door opened (admin -> server)", lambda: net_run.NetRun.send(adm, 197, body), wait=2)
            rec.step("door state on the server", lambda: run.lua(f"local o = getCell():getGridSquare({dx},{dy},{dz}):getObjects():get({di}) emit('open=' .. tostring(o:IsOpen()))"), wait=1)
        if "LightSwitch" in objs:
            lx, ly, lz, li = objs["LightSwitch"]
            body = struct.pack(">iiiBBB", lx, ly, lz, li, 1, 1)
            rec.step("197 light switch on (admin -> server)", lambda: net_run.NetRun.send(adm, 197, body), wait=2)
            body = struct.pack(">BhiibhB", 1, li, lx, ly, lz, 0, 0)
            netobj = struct.pack(">Bhiib", 1, li, lx, ly, lz)
            light = netobj + bytes([1, 1, 0, 0, 0]) + struct.pack(">fffff", 0.0, 0.0, 1.0, 1.0, 1.0)
            rec.step("214 custom light settings (admin -> server)", lambda: net_run.NetRun.send(adm, 214, light), wait=2)
        if "Curtain" in objs:
            cx, cy, cz, ci = objs["Curtain"]
            ov = struct.pack(">Bhiib", 1, ci, cx, cy, cz) + utf("books&misc_01_58") + struct.pack(">ffff", -1.0, -1.0, -1.0, -1.0)
            rec.step("211 overlay sprite (admin -> server)", lambda: net_run.NetRun.send(adm, 211, ov), wait=2)
        comp = struct.pack(">iii", ax + 6, ay, az) + utf("location_community_school_01_7") + struct.pack(">f", 12.5)
        rec.step("207 compost (admin -> server)", lambda: net_run.NetRun.send(adm, 207, comp), wait=2)
        rec.step("194 iso region full update request (ann)", lambda: net_run.NetRun.send(ann, 194, b""), wait=3)
        # sacrificial bots: a capability violation kicks the sender
        for name, label, ty, body in (
                ("vic1", "130 add object (no capability)", 130, struct.pack(">fff", float(ax + 4), float(ay + 3), float(az)) + utf("location_community_school_01_7")),
                ("vic2", "139 sledgehammer destroy (no capability)", 139, struct.pack(">iibh", ax + 2, ay + 2, az, max(n_obj - 1, 0))),
                ("vic3", "126 remove items (no capability)", 126, b"\x07" + struct.pack(">hhi", 0, 1, 999999))):
            try:
                v = run.bot(name)
            except Exception as e:  # noqa: BLE001
                rec.events.append({"label": label, "result": "EXC " + repr(e)})
                continue
            v._set_position(ann.x, ann.y, ann.z)
            time.sleep(2)
            rec.step(label, lambda v=v, ty=ty, body=body: (net_run.NetRun.send(v, ty, body), time.sleep(2), run.kicked(v))[-1], wait=3, bots=("ann", "admin", name))
        rec.step("objects on the 139 square afterwards", lambda: run.lua(
            f"local sq = getCell():getGridSquare({ax + 2},{ay + 2},{az}) emit('n=' .. sq:getObjects():size() .. ' before=' .. {n_obj})"), wait=1)
        # late joiner
        t_join = time.time()
        bob = run.bot("bob")
        time.sleep(8)
        late = {}
        for ts, t, body in run.since("bob", t_join - 60):
            late.setdefault(t, 0)
            late[t] += 1
        rec.events.append({"label": "late joiner packet counts", "result": {str(k): v for k, v in sorted(late.items())},
                           "bob_packets": [(round(ts - t_join, 3), t, body.hex()) for ts, t, body in run.taps["bob"] if t in KEEP and t not in (144, 215)][:80]})
        print("late joiner counts", sorted(late.items()))
        rec.events.append({"label": "server log", "result": run.server_log_lines("Error")[:30] + run.server_log_lines("nconsistent")[:30]})
        out_file = OUT_DIR / f"{run.run_id}.json"
        out_file.write_text(json.dumps(rec.events, indent=1))
        print("wrote", out_file)


if __name__ == "__main__":
    main(int(sys.argv[1]) if len(sys.argv) > 1 else 27660)
