#!/usr/bin/env python3
"""Faction, safehouse, war, trading and medical-check experiments on the stock dedicated server (spec/protocol/factions-safehouses.md).
Run: python3 tools/oracle/mp_people_social.py [--port 27624] [--only faction,safehouse,war,trade,medical]. Results:
.local/golden/multiplayer/people/social-*.jsonl. The server runs in debug mode so a rejected packet is logged and dropped but nobody is kicked.
Bots: ann, bob, cat, the admin account; dan joins at the end (late joiner).
"""
import argparse
import struct
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mp_people_common import *  # noqa: F401,F403,E402
from mp_run import MpRun  # noqa: E402
import packets as P  # noqa: E402

FACTION_TYPES = {245, 246, 247, 248, 249, 250, 251, 252, 253, 254}
SAFE_TYPES = {279, 280, 281, 282, 283, 284, 285, 286, 287, 288}
CHAT_TYPES = {270, 271, 275, 276}


def decode_meta(body):
    """Decode packet 110 (meta data): safehouse, non-PvP zone and faction saves."""
    r = P.Reader(body)
    out = {"safehouses": [], "zones": [], "factions": []}
    n = r.i32()
    for _ in range(n):
        s = {"x": r.i32(), "y": r.i32(), "w": r.i32(), "h": r.i32(), "owner": r.utf(), "hit_points": r.i32()}
        s["players"] = [r.utf() for _ in range(r.i32())]
        s["last_visited"], s["title"], s["created"], s["location"] = r.i64(), r.utf(), r.i64(), r.utf()
        s["respawn"] = [r.utf() for _ in range(r.i32())]
        out["safehouses"].append(s)
    for _ in range(r.i32()):
        out["zones"].append({"x": r.i32(), "y": r.i32(), "x2": r.i32(), "y2": r.i32(), "size": r.i32(), "title": r.utf()})
    for _ in range(r.i32()):
        f = {"name": r.utf(), "owner": r.utf()}
        cnt = r.i32()
        f["tag"] = None
        if r.u8():
            f["tag"] = r.utf()
            f["color"] = [round(r.f32(), 4), round(r.f32(), 4), round(r.f32(), 4)]
        f["players"] = [r.utf() for _ in range(cnt)]
        out["factions"].append(f)
    out["designation_zones"] = r.i32()
    out["left"] = r.left
    return out


FIND_BUILDING = LUA_P + r"""
local p = pl('%s')
local cell = getCell()
local px, py = math.floor(p:getX()), math.floor(p:getY())
local ok_rooms = {bathroom=1,bedroom=1,closet=1,fishingstorage=1,garage=1,hall=1,kidsbedroom=1,kitchen=1,laundry=1,livingroom=1,diningroom=1,sewingroom=1,office=1,emptyoutside=1,empty=1}
local seenB, n = {}, 0
for dx = -60, 60, 3 do for dy = -60, 60, 3 do
  local sq = cell:getGridSquare(px + dx, py + dy, 0)
  local b = sq and sq:getBuilding()
  if b and not seenB[b] and n < 6 then
    seenB[b] = true
    local d = b:getDef()
    local bx, by, bw, bh = d:getX(), d:getY(), d:getW(), d:getH()
    local good, bed, found = true, false, nil
    for x = bx, bx + bw - 1 do for y = by, by + bh - 1 do
      local s2 = cell:getGridSquare(x, y, 0)
      local r = s2 and s2:getRoom()
      if r then
        local nm = r:getName()
        if not ok_rooms[nm] then good = false end
        if nm == 'bedroom' or nm == 'livingroom' then bed = true end
        if not found then found = s2 end
      end
    end end
    if good and bed and found then
      n = n + 1
      emit(string.format('cand %%d %%d %%d bx=%%d by=%%d bw=%%d bh=%%d', found:getX(), found:getY(), found:getZ(), bx, by, bw, bh))
    end
  end
end end
emit('count ' .. n)
"""


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=27624)
    ap.add_argument("--only", default="faction,safehouse,war,trade,medical")
    ap.add_argument("--ini", action="append", default=[])
    args = ap.parse_args()
    only = set(args.only.split(","))
    log = Log("social")
    ini = ["PlayerSafehouse=true", "FactionPlayersRequiredForTag=2", "War=true", "WarStartDelay=60", "WarDuration=60", "WarSafehouseHitPoints=2",
           "SafehouseAllowTrepass=false"] + args.ini
    with MpRun(args.port, ini=ini, debug=True) as run:
        t_start = time.time()
        bots = {}
        for u in ("ann", "bob", "cat"):
            bots[u] = run.bot(u)
        adm = bots["admin"] = run.admin_bot()
        ann, bob, cat = bots["ann"], bots["bob"], bots["cat"]
        users = ["ann", "bob", "cat", "admin"]
        ids = {u: player_id(run, u) for u in users}
        log("online_ids", ids=ids)
        ax, ay, az = where(run, "ann")
        for i, b in enumerate((bob, cat, adm)):
            b._set_position(ax + 2 + i, ay + 1, az)
        time.sleep(3)

        def act(label, sender, t, body, watch=None, types=None, wait=1.5, direction="c2s"):
            """Send one packet as `sender`, then log the packets of `types` every user (or `watch`) received."""
            watch = watch or users
            t0 = time.time()
            run.send(sender, t, body)
            time.sleep(wait)
            got = {u: seen(run, u, t0, types) for u in watch}
            got = {u: g for u, g in got.items() if g}
            log("act", label=label, sent=t, body=body if isinstance(body, dict) else "raw", got=got, kicked=[u for u in users if run.kicked(bots[u])],
                anti=run.server_log_lines("Anti-cheat")[-2:])
            return got

        def ac_lines(n=3):
            return run.server_log_lines("Anti-cheat")[-n:]

        # ---------------------------------------------------------------------------------------------- factions
        if "faction" in only:
            F = FACTION_TYPES | CHAT_TYPES
            act("create title too short (2)", ann, 252, {"title": "ab", "username": "ann"}, types=F)
            act("create title too long (16)", ann, 252, {"title": "x" * 16, "username": "ann"}, types=F)
            act("create empty title", ann, 252, {"title": "", "username": "ann"}, types=F)
            got = act("create Reds (ann)", ann, 252, {"title": "Reds", "username": "ann"}, types=F)
            act("create duplicate Reds (bob)", bob, 252, {"title": "Reds", "username": "bob"}, types=F)
            act("create while owner of a faction (ann)", ann, 252, {"title": "Again", "username": "ann"}, types=F)
            act("create for another player (bob makes Blues for cat)", bob, 252, {"title": "Blues", "username": "cat"}, types=F)
            act("create 3 chars (min)", bob, 252, {"title": "Abc", "username": "bob"}, types=F)
            act("disband Abc by non-owner (cat)", cat, 251, {"faction": "Abc"}, types=F)
            act("disband Abc by owner (bob)", bob, 251, {"faction": "Abc"}, types=F)
            act("create 15 chars (max)", bob, 252, {"title": "y" * 15, "username": "bob"}, types=F)
            act("disband 15 chars", bob, 251, {"faction": "y" * 15}, types=F)
            act("tag before enough players (ann)", ann, 249, {"faction": "Reds", "tag": {"has_tag": 1, "tag": "RD", "color": -1}}, types=F)
            act("invite by non-owner (bob)", bob, 245, {"faction": "Reds", "host": "bob", "invited": "admin"}, types=F)
            act("invite unknown faction", ann, 245, {"faction": "Nope", "host": "ann", "invited": "bob"}, types=F)
            act("invite bob (owner)", ann, 245, {"faction": "Reds", "host": "ann", "invited": "bob"}, types=F)
            act("accept for another player (cat accepts as bob)", cat, 246, {"faction": "Reds", "host": "ann", "invited": "bob", "accepted": 1}, types=F)
            act("accept without invite (admin)", adm, 246, {"faction": "Reds", "host": "ann", "invited": "admin", "accepted": 1}, types=F)
            act("accept (bob)", bob, 246, {"faction": "Reds", "host": "ann", "invited": "bob", "accepted": 1}, types=F)
            act("accept again (bob, already member)", bob, 246, {"faction": "Reds", "host": "ann", "invited": "bob", "accepted": 1}, types=F)
            act("invite cat then decline", ann, 245, {"faction": "Reds", "host": "ann", "invited": "cat"}, types=F)
            act("decline (cat)", cat, 246, {"faction": "Reds", "host": "ann", "invited": "cat", "accepted": 0}, types=F)
            act("accept after decline (cat, invite removed)", cat, 246, {"faction": "Reds", "host": "ann", "invited": "cat", "accepted": 1}, types=F)
            # faction chat
            fid = None
            for u in users:
                for ts, t, body in run.taps[u]:
                    if t == 270 and dec("s2c", 270, body)["chat_type"] == 4:
                        fid = dec("s2c", 270, body)["chat"]
            log("faction_chat_id", id=fid)
            if fid is not None:
                t0 = time.time()
                run.send(bob, 272, {"chat": fid, "author": "bob", "text": "faction hello"})
                time.sleep(1.3)
                log("faction_chat_msg", **{u: seen(run, u, t0, {273}) for u in users})
            act("tag RD (owner, 2 players)", ann, 249, {"faction": "Reds", "tag": {"has_tag": 1, "tag": "RD", "color": -1}}, types=F)
            act("tag too long (5)", ann, 249, {"faction": "Reds", "tag": {"has_tag": 1, "tag": "ABCDE", "color": 0}}, types=F)
            act("tag empty", ann, 249, {"faction": "Reds", "tag": {"has_tag": 1, "tag": "", "color": 0}}, types=F)
            act("tag absent", ann, 249, {"faction": "Reds", "tag": {"has_tag": 0}}, types=F)
            act("tag black colour", ann, 249, {"faction": "Reds", "tag": {"has_tag": 1, "tag": "R4", "color": 0}}, types=F)
            act("tag by non-owner (bob)", bob, 249, {"faction": "Reds", "tag": {"has_tag": 1, "tag": "BB", "color": -1}}, types=F)
            act("tag with a colour", ann, 249, {"faction": "Reds", "tag": {"has_tag": 1, "tag": "RD", "color": 0x7F4020C0 - (1 << 32) if 0x7F4020C0 >= (1 << 31) else 0x7F4020C0}}, types=F)
            act("rename by non-owner", bob, 250, {"faction": "Reds", "title": "Bobs"}, types=F)
            act("rename to 1 char (owner)", ann, 250, {"faction": "Reds", "title": "R"}, types=F)
            act("rename back", ann, 250, {"faction": "R", "title": "Reds"}, types=F)
            act("stats (bob show tag, faction pvp)", bob, 254, {"player": 0, "show_tag": 1, "faction_pvp": 1}, types=F)
            act("remove member by non-owner (cat removes bob)", cat, 247, {"faction": "Reds", "username": "bob"}, types=F)
            act("remove owner", ann, 247, {"faction": "Reds", "username": "ann"}, types=F)
            act("remove member by owner (ann removes cat)", ann, 247, {"faction": "Reds", "username": "cat"}, types=F)
            act("member leaves (bob removes himself)", bob, 247, {"faction": "Reds", "username": "bob"}, types=F)
            act("re-invite and accept bob", ann, 245, {"faction": "Reds", "host": "ann", "invited": "bob"}, types=F)
            act("accept bob", bob, 246, {"faction": "Reds", "host": "ann", "invited": "bob", "accepted": 1}, types=F)
            act("owner change to member bob", ann, 248, {"faction": "Reds", "username": "bob"}, types=F)
            act("owner change by old owner again (ann is now a member)", ann, 248, {"faction": "Reds", "username": "ann"}, types=F)
            act("owner change to non-member (bob gives cat)", bob, 248, {"faction": "Reds", "username": "cat"}, types=F)
            # rename then disband: does the chat close?
            act("rename Reds -> Rd2 by owner (cat)", cat, 250, {"faction": "Reds", "title": "Rd2"}, types=F)
            act("disband Rd2 (owner cat)", cat, 251, {"faction": "Rd2"}, types=F)
            if fid is not None:
                t0 = time.time()
                run.send(bob, 272, {"chat": fid, "author": "bob", "text": "after disband"})
                time.sleep(1.3)
                log("faction_chat_after_disband", **{u: seen(run, u, t0, {273}) for u in users})
            # a second faction with 2 members to test duplicate tag
            act("create Reds again (ann)", ann, 252, {"title": "Reds", "username": "ann"}, types=F)
            act("invite bob", ann, 245, {"faction": "Reds", "host": "ann", "invited": "bob"}, types=F)
            act("accept bob", bob, 246, {"faction": "Reds", "host": "ann", "invited": "bob", "accepted": 1}, types=F)
            act("tag RD", ann, 249, {"faction": "Reds", "tag": {"has_tag": 1, "tag": "RD", "color": -1}}, types=F)
            act("create Blues (cat)", cat, 252, {"title": "Blues", "username": "cat"}, types=F)
            act("invite admin", cat, 245, {"faction": "Blues", "host": "cat", "invited": "admin"}, types=F)
            act("accept admin", adm, 246, {"faction": "Blues", "host": "cat", "invited": "admin", "accepted": 1}, types=F)
            act("duplicate tag RD by another owner (cat)", cat, 249, {"faction": "Blues", "tag": {"has_tag": 1, "tag": "RD", "color": -1}}, types=F)
            # who is faction: Lua view
            out = run.lua("local fs = Faction.getFactions() for i = 0, fs:size() - 1 do local f = fs:get(i) "
                          "emit(f:getName() .. ' owner=' .. f:getOwner() .. ' tag=' .. tostring(f:getTag()) .. ' players=' .. tostring(f:getPlayers():size())) end")
            log("faction_lua_view", out=out)

        # ---------------------------------------------------------------------------------------------- safehouses
        sh_id = None
        if "safehouse" in only or "war" in only:
            S = SAFE_TYPES | CHAT_TYPES
            out = run.lua(FIND_BUILDING % "ann", wait=60)
            log("buildings", out=out)
            cands = [o for o in out if o.startswith("cand")]
            if cands:
                f = cands[0].split()
                bx, by, bz = int(f[1]), int(f[2]), int(f[3])
                kv = dict(tok.split("=") for tok in f[4:])
                log("candidate", x=bx, y=by, z=bz, building=kv)
                # claim from outside first
                act("claim from outside the building", ann, 286, {"player": 0, "title": "Outside", "x": float(bx), "y": float(by), "z": 0.0}, types=S)
                ann._set_position(bx + 0.5, by + 0.5, bz)
                time.sleep(4)
                log("ann_at", pos=where(run, "ann"))
                act("claim Home1 (ann)", ann, 286, {"player": 0, "title": "Home1", "x": float(bx), "y": float(by), "z": 0.0}, types=S, wait=2.5)
            else:
                log("no_building_found")
            out = run.lua("local l = SafeHouse.getSafehouseList() for i = 0, l:size() - 1 do local s = l:get(i) emit(s:getTitle() .. ' owner=' .. s:getOwner() .. ' id=' .. s:getOnlineID() .. ' x=' .. s:getX() .. ' y=' .. s:getY() .. ' w=' .. s:getW() .. ' h=' .. s:getH()) end")
            log("safehouse_lua_view", out=out)
            if out and "id=" in out[0]:
                sh_id = int(out[0].split("id=")[1].split()[0])
        if "safehouse" in only and sh_id is not None:
            S = SAFE_TYPES | CHAT_TYPES
            act("invite bob by non-owner (cat)", cat, 279, {"safehouse": sh_id, "invited": "bob", "owner": "cat"}, types=S)
            act("invite unknown safehouse id", ann, 279, {"safehouse": 12345, "invited": "bob", "owner": "ann"}, types=S)
            act("invite bob (owner)", ann, 279, {"safehouse": sh_id, "invited": "bob", "owner": "ann"}, types=S)
            act("accept without invite (cat)", cat, 280, {"safehouse": sh_id, "invited": "cat", "owner": "ann", "accepted": 1}, types=S)
            act("accept (bob)", bob, 280, {"safehouse": sh_id, "invited": "bob", "owner": "ann", "accepted": 1}, types=S, wait=2.0)
            act("respawn flag by member (bob)", bob, 283, {"safehouse": sh_id, "username": "bob", "respawn": 1}, types=S)
            act("respawn flag for another member by a member (bob for ann)", bob, 283, {"safehouse": sh_id, "username": "ann", "respawn": 1}, types=S)
            act("respawn flag by non-member (cat)", cat, 283, {"safehouse": sh_id, "username": "cat", "respawn": 1}, types=S)
            act("respawn flag off (bob)", bob, 283, {"safehouse": sh_id, "username": "bob", "respawn": 0}, types=S)
            act("title by member (bob)", bob, 284, {"safehouse": sh_id, "title": "Bobs"}, types=S)
            act("title empty (owner)", ann, 284, {"safehouse": sh_id, "title": ""}, types=S)
            act("title by owner", ann, 284, {"safehouse": sh_id, "title": "Home2"}, types=S)
            act("owner change by member (bob to bob)", bob, 282, {"safehouse": sh_id, "username": "bob"}, types=S)
            act("owner change to non-member (cat)", ann, 282, {"safehouse": sh_id, "username": "cat"}, types=S)
            act("owner change to cat by cat (now owner?)", cat, 282, {"safehouse": sh_id, "username": "ann"}, types=S)
            out = run.lua("local l = SafeHouse.getSafehouseList() for i = 0, l:size() - 1 do local s = l:get(i) emit(s:getTitle() .. ' owner=' .. s:getOwner() .. ' players=' .. tostring(s:getPlayers():size())) end")
            log("safehouse_lua_view_after_owner", out=out)
            # whoever is the owner now:
            owner = out[0].split("owner=")[1].split()[0] if out else "ann"
            obot = bots[owner]
            act(f"remove member by non-member", adm, 281, {"safehouse": sh_id, "username": "bob"}, types=S)
            act(f"remove member by owner ({owner})", obot, 281, {"safehouse": sh_id, "username": "ann" if owner != "ann" else "bob"}, types=S)
            act("remove owner", obot, 281, {"safehouse": sh_id, "username": owner}, types=S)
            # trespass: bob inside while not a member
            ann_pos = where(run, owner)
            bob._set_position(ann_pos[0] + 1, ann_pos[1], ann_pos[2])
            t0 = time.time()
            time.sleep(40)
            log("trespass_40s", bob=seen(run, "bob", t0, {223}), bob_pos=where(run, "bob"), safehouse_pos=ann_pos)
            act("release by non-owner (bob)", bob, 285, {"safehouse": sh_id}, types=S)
            act("release (owner)", obot, 285, {"safehouse": sh_id}, types=S)
            # safezone by admin
            sx, sy = int(ax) + 15, int(ay) - 25
            act("safezone by plain user (cat)", cat, 287, {"player": ids["cat"], "title": "ZoneC", "x": sx, "y": sy, "w": 10, "h": 10}, types=S)
            act("safezone by admin for bob", adm, 287, {"player": ids["bob"], "title": "ZoneB", "x": sx, "y": sy, "w": 10, "h": 10}, types=S)
            act("safezone intersecting", adm, 287, {"player": ids["cat"], "title": "ZoneI", "x": sx + 5, "y": sy + 5, "w": 10, "h": 10}, types=S)
            act("safezone too big (150x150)", adm, 287, {"player": ids["cat"], "title": "ZoneBig", "x": sx - 50, "y": sy + 60, "w": 150, "h": 150}, types=S)
            act("safezone exactly 20000 (200x100)", adm, 287, {"player": ids["cat"], "title": "ZoneMax", "x": sx - 50, "y": sy + 60, "w": 200, "h": 100}, types=S)
            act("safezone 20001", adm, 287, {"player": ids["ann"], "title": "ZoneMax1", "x": sx - 50, "y": sy + 30, "w": 20001, "h": 1}, types=S)
            out = run.console('addtosafehouse "ZoneB" "ann"', wait=2)
            log("console_addtosafehouse", out=out, ann=seen(run, "ann", time.time() - 3, {279}))
            out = run.console('kickfromsafehouse "ZoneB" "ann"', wait=2)
            log("console_kickfromsafehouse", out=out)
            out = run.console('releasesafehouse "ZoneB"', wait=2)
            log("console_releasesafehouse", out=out)

        # ---------------------------------------------------------------------------------------------- war
        if "war" in only:
            W = {267, 268, 285, 288}
            out = run.lua("local l = SafeHouse.getSafehouseList() for i = 0, l:size() - 1 do local s = l:get(i) emit(s:getTitle() .. ' id=' .. s:getOnlineID()) end")
            log("safehouses_before_war", out=out)
            zid = None
            act("safezone for war tests (admin for ann)", adm, 287, {"player": ids["ann"], "title": "WarHouse", "x": int(ax) + 25, "y": int(ay) + 5, "w": 10, "h": 10}, types=SAFE_TYPES)
            out = run.lua("local l = SafeHouse.getSafehouseList() for i = 0, l:size() - 1 do local s = l:get(i) if s:getTitle() == 'WarHouse' then emit('id=' .. s:getOnlineID()) end end")
            if out and "id=" in out[0]:
                zid = int(out[0].split("=")[1])
            log("war_house", id=zid)
            if zid is not None:
                t_war = time.time()
                act("war claim as other player (cat)", cat, 267, {"safehouse": zid, "attacker": "cat", "state": 4}, types=W, wait=2)
                act("war claim for another attacker (cat as bob)", cat, 267, {"safehouse": zid, "attacker": "bob", "state": 4}, types=W)
                act("war accept by non-owner (bob)", bob, 267, {"safehouse": zid, "attacker": "cat", "state": 5}, types=W)
                act("war accept by owner (ann)", ann, 267, {"safehouse": zid, "attacker": "cat", "state": 5}, types=W, wait=2)
                t1 = time.time()
                time.sleep(75)
                log("war_timeline_accept", t_after_accept=round(time.time() - t1, 1), events={u: seen(run, u, t1, {268}) for u in ("ann", "cat")})
                act("war claim again then refuse", cat, 267, {"safehouse": zid, "attacker": "cat", "state": 4}, types=W)
                act("refuse by owner", ann, 267, {"safehouse": zid, "attacker": "cat", "state": 3}, types=W, wait=4)
                act("war claim, cancel by attacker", cat, 267, {"safehouse": zid, "attacker": "cat", "state": 4}, types=W)
                act("cancel", cat, 267, {"safehouse": zid, "attacker": "cat", "state": 6}, types=W, wait=3)
                t1 = time.time()
                time.sleep(75)
                log("war_timeline_cancel", events={u: seen(run, u, t1, {268}) for u in ("ann", "cat")})
                t1 = time.time()
                act("war claim unanswered", bob, 267, {"safehouse": zid, "attacker": "bob", "state": 4}, types=W)
                time.sleep(70)
                log("war_timeline_unanswered", events={u: seen(run, u, t1, {268, 285, 288}) for u in ("ann", "bob")})
                out = run.lua("local l = SafeHouse.getSafehouseList() for i = 0, l:size() - 1 do local s = l:get(i) emit(s:getTitle() .. ' hp=' .. s:getHitPoints()) end")
                log("war_hitpoints", out=out)

        # ---------------------------------------------------------------------------------------------- trading and medical
        if "trade" in only:
            T = {261, 262, 263, 264, 265, 266, 125, 126}
            for i, b in enumerate((bob, cat)):
                b._set_position(ax + 2 + i, ay + 1, az)
            time.sleep(3)
            item_a = give(run, "ann", "Base.Axe")
            item_b = give(run, "bob", "Base.Hammer")
            log("items", ann=item_a, bob=item_b)
            act("accept without request (bob)", bob, 262, {"sender": 0, "other": ids["ann"]}, types=T)
            act("request ann->bob", ann, 261, {"sender": 0, "other": ids["bob"]}, types=T)
            act("request ann->self", ann, 261, {"sender": 0, "other": ids["ann"]}, types=T)
            act("add item before accept", ann, 264, {"sender": 0, "other": ids["bob"], "item": item_a}, types=T)
            act("accept (bob)", bob, 262, {"sender": 0, "other": ids["ann"]}, types=T)
            act("add item (ann)", ann, 264, {"sender": 0, "other": ids["bob"], "item": item_a}, types=T)
            act("add item not owned (ann adds bob's item)", ann, 264, {"sender": 0, "other": ids["bob"], "item": item_b}, types=T)
            act("add item (bob)", bob, 264, {"sender": 0, "other": ids["ann"], "item": item_b}, types=T)
            act("remove item (bob)", bob, 265, {"sender": 0, "other": ids["ann"], "item": item_b}, types=T)
            act("add item again (bob)", bob, 264, {"sender": 0, "other": ids["bob" if False else "ann"], "item": item_b}, types=T)
            act("finalize before seal", ann, 266, {"sender": 0, "other": ids["bob"], "state": 3}, types=T)
            act("seal (ann)", ann, 266, {"sender": 0, "other": ids["bob"], "state": 1}, types=T)
            act("finalize with one seal", ann, 266, {"sender": 0, "other": ids["bob"], "state": 3}, types=T)
            act("seal (bob)", bob, 266, {"sender": 0, "other": ids["ann"], "state": 1}, types=T)
            act("finalize (ann)", ann, 266, {"sender": 0, "other": ids["bob"], "state": 3}, types=T, wait=3)
            out = run.lua(LUA_P + "for _, n in ipairs({'ann','bob'}) do local p = pl(n) emit(n .. ' axe=' .. p:getInventory():getCountType('Base.Axe') .. ' hammer=' .. p:getInventory():getCountType('Base.Hammer')) end")
            log("inventories_after_trade", out=out)
            act("request again then reject", ann, 261, {"sender": 0, "other": ids["bob"]}, types=T)
            act("reject (bob)", bob, 263, {"sender": 0, "other": ids["ann"]}, types=T)
            act("accept after reject", bob, 262, {"sender": 0, "other": ids["ann"]}, types=T)
            # far away request
            bob._set_position(ax + 12, ay, az)
            time.sleep(1.5)
            bob._set_position(ax + 24, ay, az)
            time.sleep(1.5)
            bob._set_position(ax + 36, ay, az)
            time.sleep(2)
            act("request while 36 tiles apart", ann, 261, {"sender": 0, "other": ids["bob"]}, types=T)
            act("close window state (ann) with no trade", ann, 266, {"sender": 0, "other": ids["bob"], "state": 0}, types=T)
            bob._set_position(ax + 24, ay, az); time.sleep(1.5)
            bob._set_position(ax + 12, ay, az); time.sleep(1.5)
            bob._set_position(ax + 2, ay + 1, az); time.sleep(2)
        if "medical" in only:
            M = {35, 36, 37, 24}
            bob._set_position(ax + 2, ay + 1, az); time.sleep(2)
            act("medical request ann->bob (close)", ann, 35, {"sender": 0, "other": ids["bob"]}, types=M)
            act("medical accept (bob)", bob, 36, {"sender": 0, "other": ids["ann"]}, types=M)
            act("medical accept again (no request)", bob, 36, {"sender": 0, "other": ids["ann"]}, types=M)
            act("medical request then reject", ann, 35, {"sender": 0, "other": ids["bob"]}, types=M)
            act("medical reject (bob)", bob, 37, {"sender": 0, "other": ids["ann"]}, types=M)
            bob._set_position(ax + 6, ay + 1, az); time.sleep(2)
            act("medical request at 6 tiles", ann, 35, {"sender": 0, "other": ids["bob"]}, types=M)
            bob._set_position(ax + 2, ay + 1, az); time.sleep(2)
            t0 = time.time()
            run.send(ann, 24, {"type": 0, "viewer": 0, "viewed": ids["bob"]})
            time.sleep(2)
            run.lua(LUA_P + "local p = pl('bob') p:getBodyDamage():getBodyParts():get(0):setScratched(true, true) emit('scratched')")
            time.sleep(2)
            log("body_damage_stream", ann=seen(run, "ann", t0, {24}), types=types_since(run, "ann", t0))
            run.send(ann, 24, {"type": 1, "viewer": 0, "viewed": ids["bob"]})

        # ---------------------------------------------------------------------------------------------- late joiner
        dan = run.bot("dan")
        metas = [dec("s2c", 110, b) for ts, t, b in run.taps["dan"] if t == 110]
        raw = [b for ts, t, b in run.taps["dan"] if t == 110]
        log("late_joiner_meta", count=len(raw), decoded=[decode_meta(b) for b in raw][:2])
        log("late_joiner_types", types=types_since(run, "dan", 0), chats=[dec("s2c", 270, b) for ts, t, b in run.taps["dan"] if t == 270])
        # reconnect an existing member: chat membership comes back
        ann.close()
        time.sleep(3)
        ann2 = run.bot("ann")
        log("rejoin_ann", chats=[dec("s2c", 270, b) for ts, t, b in run.taps["ann"] if t == 270][-10:], tabs=[dec("s2c", 275, b) for ts, t, b in run.taps["ann"] if t == 275][-6:])
        log("done", seconds=round(time.time() - t_start, 1), run_id=run.run_id)


if __name__ == "__main__":
    main()
