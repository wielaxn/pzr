"""More phases for net_run.py (registered on import)."""
import math
import time

import packets as P
from net_run import (NetRun, body_parts, fnum, give_item, hit_player_packet, hit_zombie_packet, lua_vals, player_state, register,
                     spawn_zombie_at, zombie_bite_packet, zombie_state)

HIT, ZOMBIE_HIT_PLAYER = 152, 159
BODY_TYPES = (24, 167, 168, 169, 170, 171, 172)


def two_bots(run):
    a = run.bots[0] if run.bots else run.add_bot("botA")
    b = run.add_bot("botB") if len(run.bots) < 2 else run.bots[1]
    # put B three tiles from A
    b._set_position(a.x + 3, a.y, a.z)
    time.sleep(3)
    for bot, name in ((a, "botA"), (b, "botB")):
        bot.online_id = int(player_state(run, name)["id"])   # the bot's own id is overwritten when another player connects
    run.event("online_ids", a=a.online_id, b=b.online_id)
    return a, b


@register("hitzombie")
def phase_hitzombie(run: NetRun):
    """Player hits a zombie: what the server does with the damage the client claims."""
    a, b = two_bots(run)
    bat, _ = give_item(run, "botA", "Base.BaseballBat")
    run.event("weapon", item=bat)
    results = []
    for claimed in (0.0, 0.1, 0.5, 1.0, 2.0, 5.0, 50.0, 200.0, 250.0, -5.0):
        zid = spawn_zombie_at(run, int(a.x) + 2, int(a.y))
        if zid is None:
            run.event("no_zombie", claimed=claimed)
            continue
        before = zombie_state(run, zid)
        t0 = time.time()
        run.send(a, HIT, hit_zombie_packet(0, bat, a.online_id, zid, claimed))
        time.sleep(1.6)
        after = zombie_state(run, zid)
        seen_b = run.decoded("botB", t0, {HIT}, "s2c")
        seen_a = run.decoded("botA", t0, {HIT, 24, 159}, "s2c")
        res = {"claimed": claimed, "before": before, "after": after, "kicked": run.kicked(a),
               "b_saw": [{"t": s["t"], "status": s["status"], "damage": [h["damage"] for r in (s["body"] or {}).get("reports", []) for h in r["hits"]]} for s in seen_b],
               "a_saw": [s["type"] for s in seen_a]}
        run.event("hitzombie_result", **res)
        results.append(res)
        time.sleep(3.2)   # the attack-rate check
    return results


def set_safety(run, names, enabled):
    for n in names:
        run.lua(f"local ps = getOnlinePlayers() for i = 0, ps:size() - 1 do local p = ps:get(i) if p:getUsername() == '{n}' then "
                f"p:getSafety():setEnabled({str(enabled).lower()}) emit('safety ' .. tostring(p:getSafety():isEnabled())) end end")


def heal(run, name):
    run.lua(f"local ps = getOnlinePlayers() for i = 0, ps:size() - 1 do local p = ps:get(i) if p:getUsername() == '{name}' then "
            "p:getBodyDamage():RestoreToFullHealth() emit('healed') end end")


def pvp_options(run):
    return run.lua("emit('pvp=' .. tostring(getServerOptions():getOption('PVP')) .. ' safety=' .. tostring(getServerOptions():getOption('SafetySystem')) "
                   ".. ' safetyToggle=' .. tostring(getServerOptions():getOption('SafetyToggleTimer')) .. ' safetyCooldown=' .. tostring(getServerOptions():getOption('SafetyCooldownTimer')))")


@register("hitplayer")
def phase_hitplayer(run: NetRun):
    """Player hits player: who rolls the hit and the damage; what the victim's client is sent."""
    a, b = two_bots(run)
    run.event("options", out=pvp_options(run))
    bat, _ = give_item(run, "botA", "Base.BaseballBat")
    set_safety(run, ["botA", "botB"], False)
    time.sleep(1)
    results = []
    for claimed in (0.0, 0.0, 50.0, 50.0, 200.0, 200.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0):
        heal(run, "botB")
        time.sleep(1.2)
        before = player_state(run, "botB")
        t0 = time.time()
        run.send(a, HIT, hit_player_packet(0, bat, a.online_id, b.online_id, claimed))
        time.sleep(1.8)
        after = player_state(run, "botB")
        seen_b = run.decoded("botB", t0, {HIT, 24, 152, 159}, "s2c")
        res = {"claimed": claimed, "hp_before": before.get("hp"), "hp_after": after.get("hp"), "parts": body_parts(run, "botB")[:200],
               "kicked": run.kicked(a),
               "b_saw": [{"type": s["type"], "t": s["t"], "damage": [h["damage"] for r in (s["body"] or {}).get("reports", []) for h in r["hits"]]} for s in seen_b],
               "b_types": sorted({t for _, t, _ in run.since("botB", t0)})}
        run.event("hitplayer_result", **res)
        results.append(res)
        time.sleep(3.2)
    return results


@register("bite")
def phase_bite(run: NetRun):
    """Zombie bites player: the owner reports, the server decides the wound."""
    a, b = two_bots(run)
    time.sleep(4)
    zid = spawn_zombie_at(run, int(a.x) + 2, int(a.y))
    time.sleep(3)
    own = run.lua("local zl = getCell():getZombieList() for i = 0, zl:size() - 1 do local z = zl:get(i) if z:getOnlineID() == %d then "
                  "local o = z:getOwnerPlayer() emit('owner=' .. (o and o:getUsername() or 'none')) end end" % zid)
    run.event("zombie", zid=zid, owner=own)
    # owner reports a bite on itself, part 0..16 (3 = ForeArm_R? the list order is the server's)
    for part, flags in ((3, 2), (8, 2), (6, 2), (3, 0), (3, 2 | 8), (3, 2 | 16)):
        heal(run, "botA")
        time.sleep(0.8)
        t0 = time.time()
        run.send(a, ZOMBIE_HIT_PLAYER, zombie_bite_packet(zid, a.online_id, part, flags))
        time.sleep(1.8)
        st = player_state(run, "botA")
        seen = run.decoded("botA", t0, {24, 159, 167}, "s2c")
        run.event("bite_result", part=part, flags=flags, hp=st.get("hp"), parts=body_parts(run, "botA"), a_types=sorted({t for _, t, _ in run.since("botA", t0)}),
                  b_types=sorted({t for _, t, _ in run.since("botB", t0)}), kicked=run.kicked(a),
                  relayed=[s["type"] for s in run.decoded("botB", t0, {159}, "s2c")])
        time.sleep(1)
    # non-owner reports the owner's zombie against itself, and the owner reports a zombie against the other player
    heal(run, "botB")
    t0 = time.time()
    run.send(b, ZOMBIE_HIT_PLAYER, zombie_bite_packet(zid, b.online_id, 3, 2))
    time.sleep(2)
    run.event("bite_nonowner", hp=player_state(run, "botB").get("hp"), parts=body_parts(run, "botB"), kicked=run.kicked(b))
    t0 = time.time()
    run.send(a, ZOMBIE_HIT_PLAYER, zombie_bite_packet(zid, b.online_id, 3, 2))
    time.sleep(2)
    run.event("bite_other_target", hp=player_state(run, "botB").get("hp"), parts=body_parts(run, "botB"), kicked=run.kicked(a))


def place_far(run, bot, dx, dy):
    bot._set_position(bot.x + dx, bot.y + dy, bot.z)


def bite_outcome(parts_text):
    """Summarise body_parts() text: list of (index, health, flags) of damaged parts."""
    out = []
    for tok in parts_text.split():
        i, rest = tok.split(":")
        h, fl = rest.split("/")
        if float(h) < 99.99 or fl != "----":
            out.append((int(i), float(h), fl))
    return out


@register("bite2")
def phase_bite2(run: NetRun):
    """Bite reports from the owner of a zombie: the distribution of wounds the server decides, and the checks."""
    a = run.bots[0] if run.bots else run.add_bot("botA")
    b = run.add_bot("botB")
    place_far(run, b, 14, 0)
    time.sleep(2)
    for bot, name in ((a, "botA"), (b, "botB")):
        bot.online_id = int(player_state(run, name)["id"])
    zid = spawn_zombie_at(run, int(a.x) - 2, int(a.y))
    time.sleep(3)
    own = run.lua("local zl = getCell():getZombieList() for i = 0, zl:size() - 1 do local z = zl:get(i) if z:getOnlineID() == %d then "
                  "local o = z:getOwnerPlayer() emit('owner=' .. (o and o:getUsername() or 'none')) end end" % zid)
    run.event("zombie", zid=zid, owner=own)
    tally = {}
    for part in (3, 6, 8):
        for n in range(24):
            heal(run, "botA")
            run.send(a, ZOMBIE_HIT_PLAYER, zombie_bite_packet(zid, a.online_id, part, 2))
            time.sleep(0.9)
            out = bite_outcome(body_parts(run, "botA"))
            kinds = "none"
            if out:
                kinds = ",".join(f"{i}:{fl[:3]}" for i, h, fl in out)
            tally.setdefault(part, {}).setdefault(kinds, 0)
            tally[part][kinds] += 1
        run.event("bite_tally", part=part, tally=tally[part], kicked=run.kicked(a))
    # other target: the zombie's owner names the other player: an invalid target
    heal(run, "botB")
    run.send(a, ZOMBIE_HIT_PLAYER, zombie_bite_packet(zid, b.online_id, 3, 2))
    time.sleep(2)
    run.event("bite_other_target", hp=player_state(run, "botB").get("hp"), kicked=run.kicked(a), closed=a.closed_reason)
    run.send(a, ZOMBIE_HIT_PLAYER, zombie_bite_packet(zid, b.online_id, 3, 2))
    time.sleep(2)
    run.event("bite_other_target_2", hp=player_state(run, "botB").get("hp"), kicked=run.kicked(a), phase=a.phase, closed=a.closed_reason)
    # a non-owner reports the zombie
    run.send(b, ZOMBIE_HIT_PLAYER, zombie_bite_packet(zid, b.online_id, 3, 2))
    time.sleep(2)
    run.event("bite_nonowner", hp=player_state(run, "botB").get("hp"), parts=bite_outcome(body_parts(run, "botB")), kicked=run.kicked(b))


def set_ammo(run, name, item_id, ammo):
    return run.lua(LUA_P + f"local p = pl('{name}') local w = p:getInventory():getItemWithID({item_id}) if w then w:setCurrentAmmoCount({ammo}) "
                   f"w:setRoundChambered({'true' if ammo else 'false'}) emit('ammo ' .. tostring(w:getCurrentAmmoCount()) .. ' range=' .. tostring(w:getMaxRange())) else emit('no weapon') end")


from net_run import LUA_PLAYER as LUA_P  # noqa: E402


@register("antihit")
def phase_antihit(run: NetRun):
    """Which hit reports the server accepts: weapon range, rate, ammo, foreign weapon. Run with --debug (no kicks)."""
    a, b = two_bots(run)
    bat, _ = give_item(run, "botA", "Base.BaseballBat")
    pistol, _ = give_item(run, "botA", "Base.Pistol")
    run.event("weapons", bat=bat, pistol=pistol, bat_range=run.lua(LUA_P + f"emit('range=' .. tostring(pl('botA'):getInventory():getItemWithID({bat}):getMaxRange()))"),
              log=run.lua(LUA_P + "emit('pistol range=' .. tostring(pl('botA'):getInventory():getItemWithID(%d):getMaxRange()))" % pistol))
    run.lua(LUA_P + "local p = pl('botB') p:getSafety():setEnabled(false) pl('botA'):getSafety():setEnabled(false) emit('ok')")
    ax, ay = int(a.x), int(a.y)
    for d in (2, 4, 6, 7, 8, 10, 14, 30):
        zid = spawn_zombie_at(run, ax - d, ay)
        if zid is None:
            run.event("no_zombie", d=d)
            continue
        t0 = time.time()
        run.send(a, HIT, hit_zombie_packet(0, bat, a.online_id, zid, 1.0))
        time.sleep(1.5)
        after = zombie_state(run, zid)
        real = fnum(after.get("zx"))
        run.event("range_bat", d=d, zhp=after.get("zhp", "gone"), dist=None if real is None else round(abs(real - a.x), 2),
                  relayed=len(run.since("botB", t0, {HIT})))
        time.sleep(3.5)
    # rate: two hits 0.1 s apart, two hits 1 s apart
    for gap in (0.1, 0.3, 0.5, 1.0):
        zid = spawn_zombie_at(run, ax - 2, ay)
        t0 = time.time()
        run.send(a, HIT, hit_zombie_packet(0, bat, a.online_id, zid, 0.5))
        time.sleep(gap)
        run.send(a, HIT, hit_zombie_packet(0, bat, a.online_id, zid, 0.5))
        time.sleep(1.5)
        run.event("rate_bat", gap=gap, zhp=zombie_state(run, zid).get("zhp", "gone"), relayed=len(run.since("botB", t0, {HIT})))
        time.sleep(3.5)
    # firearm: with and without ammo
    for ammo in (6, 0, 6):
        zid = spawn_zombie_at(run, ax - 4, ay)
        out = set_ammo(run, "botA", pistol, ammo)
        t0 = time.time()
        run.send(a, HIT, hit_zombie_packet(0, pistol, a.online_id, zid, 0.3))
        time.sleep(1.5)
        run.event("firearm", ammo=ammo, set=out, zhp=zombie_state(run, zid).get("zhp", "gone"), relayed=len(run.since("botB", t0, {HIT})),
                  ammo_after=run.lua(LUA_P + "emit('ammo=' .. tostring(pl('botA'):getInventory():getItemWithID(%d):getCurrentAmmoCount()))" % pistol))
        time.sleep(3.5)
    # a weapon that is not in the sender's inventory (B's own bat)
    bat_b, _ = give_item(run, "botB", "Base.BaseballBat")
    zid = spawn_zombie_at(run, ax - 2, ay)
    run.send(a, HIT, hit_zombie_packet(0, bat_b, a.online_id, zid, 1.0))
    time.sleep(1.5)
    run.event("foreign_weapon", zhp=zombie_state(run, zid).get("zhp", "gone"))
    # a made-up weapon id
    run.send(a, HIT, hit_zombie_packet(0, 123456, a.online_id, zid, 1.0))
    time.sleep(1.5)
    run.event("missing_weapon", zhp=zombie_state(run, zid).get("zhp", "gone"))
    # player hit at long distance: B 100 and 200 tiles away
    for far in (30, 60, 100, 140):
        place_far(run, b, far, 0)
        time.sleep(1.5)
        heal(run, "botB")
        t0 = time.time()
        run.send(a, HIT, hit_player_packet(0, bat, a.online_id, b.online_id, 1.0))
        time.sleep(2)
        run.event("long_player_hit", far=far, hp=player_state(run, "botB").get("hp"), relayed=len(run.since("botB", t0, {HIT})))
        place_far(run, b, -far, 0)
        time.sleep(4)
    run.event("antihit_log", lines=run.server_log_lines("Anti-cheat")[:30])


@register("speed")
def phase_speed(run: NetRun):
    """Player position updates: what the server does with a large jump (non-debug server: kicks)."""
    a = run.bots[0] if run.bots else run.add_bot("botA")
    time.sleep(18)    # the speed check starts after the first 15 s
    def server_xy():
        st = player_state(run, "botA")
        return round(float(st["x"]), 1), round(float(st["y"]), 1)
    run.event("start", server=server_xy(), client=(round(a.x, 1), round(a.y, 1)))
    for jump, interval in ((15, 0.4), (60, 0.4), (150, 0.4), (150, 0.2), (400, 0.2), (400, 0.2)):
        if run.kicked(a):
            run.event("bot_gone", phase=a.phase, closed=a.closed_reason)
            break
        a.update_idle_s = interval
        a.update_moving_s = interval
        place_far(run, a, jump, 0)
        t0 = time.time()
        samples = []
        while time.time() - t0 < 5.0:
            time.sleep(0.5)
            try:
                samples.append(round(server_xy()[0] - a.x, 1))
            except Exception:  # noqa: BLE001
                samples.append("gone")
        run.event("jump", jump=jump, interval=interval, server_minus_client_x=samples, phase=a.phase, closed=a.closed_reason)
        time.sleep(2)
    run.event("speed_log", lines=run.server_log_lines("Anti-cheat")[:30])


def item_ids(run, name):
    out = run.lua(LUA_P + f"local p = pl('{name}') local its = p:getInventory():getItems() local s = '' for i = 0, its:size() - 1 do "
                  "local it = its:get(i) s = s .. it:getID() .. ':' .. it:getFullType() .. ' ' end emit(s)")
    return out[0] if out else ""


def floor_items(run, x, y, z=0):
    out = run.lua(f"local sq = getCell():getGridSquare({x},{y},{z}) local s = '' if sq then local wo = sq:getWorldObjects() "
                  "for i = 0, wo:size() - 1 do local it = wo:get(i):getItem() s = s .. it:getID() .. ':' .. it:getFullType() .. ' ' end end emit(s)")
    return out[0] if out else ""


def tx_request(slot, items, tx_id=1, **kw):
    return {"id": tx_id, "state": 1, "player": slot, "entries": items, "flags": 0, **kw}


def container_player(slot):
    return {"type": 7, "player": slot}


def container_floor(x, y, z=0):
    return {"type": 9, "x": x, "y": y, "z": z, "floor": []}


def container_bag(slot, item):
    return {"type": 8, "player": slot, "item": item}


def container_world_item(x, y, z, item):
    return {"type": 2, "x": x, "y": y, "z": z, "item": item}


def tx_replies(run, bot_name, t0):
    out = []
    for ts, t, body in run.since(bot_name, t0, {120}):
        d, st = P.decode_body("s2c", 120, body)
        out.append({"t": round(ts - t0, 2), "state": None if not d else d.get("state"), "id": None if not d else d.get("id"), "dec": st,
                    "duration_ms": None if not d else d.get("duration_ms")})
    return out


@register("items")
def phase_items(run: NetRun):
    """Item transactions between containers: what the server accepts, when it moves the item, what it sends back."""
    a, b = two_bots(run)
    ax, ay = int(a.x), int(a.y)
    axe, _ = give_item(run, "botA", "Base.Axe")
    plank, _ = give_item(run, "botA", "Base.Plank")
    bag, _ = give_item(run, "botA", "Base.Bag_DuffelBag")
    b_axe, _ = give_item(run, "botB", "Base.Axe")
    run.event("inventory", ids=item_ids(run, "botA"), axe=axe, plank=plank, bag=bag)

    def go(label, entries, wait=4.0, tx_id=1, **kw):
        t0 = time.time()
        run.send(a, 120, tx_request(0, entries, tx_id, **kw))
        time.sleep(wait)
        run.event("tx", label=label, replies=tx_replies(run, "botA", t0), b_types=sorted({t for _, t, _ in run.since("botB", t0)} & {120, 125, 126, 129, 132}),
                  inv=item_ids(run, "botA"), floor=floor_items(run, ax, ay), kicked=run.kicked(a))

    cur = run.lua(LUA_P + "local p = pl('botA') local sq = p:getCurrentSquare() emit(string.format('sq=%d,%d,%d', sq:getX(), sq:getY(), sq:getZ()))")
    run.event("square", out=cur)
    sx, sy, sz = [int(v) for v in cur[0].split("=")[1].split(",")]
    go("drop axe on floor", [{"item": axe, "source": container_player(0), "destination": container_floor(sx, sy, sz)}], tx_id=1)
    wi = floor_items(run, sx, sy, sz)
    run.event("floor", items=wi)
    wid = None
    for tok in wi.split():
        i, t = tok.split(":")
        if t == "Base.Axe":
            wid = int(i)
    if wid is not None:
        go("pick axe from floor", [{"item": -1, "source": container_world_item(sx, sy, sz, wid), "destination": container_player(0)}], tx_id=2)
    go("plank into bag", [{"item": plank, "source": container_player(0), "destination": container_bag(0, bag)}], tx_id=3)
    go("bag back to main", [{"item": plank, "source": container_bag(0, bag), "destination": container_player(0)}], tx_id=4)
    go("item not owned", [{"item": 987654, "source": container_player(0), "destination": container_floor(sx, sy, sz)}], tx_id=5)
    go("other player's item", [{"item": b_axe, "source": container_player(0), "destination": container_floor(sx, sy, sz)}], tx_id=6)
    go("bag into itself", [{"item": bag, "source": container_player(0), "destination": container_bag(0, bag)}], tx_id=7)
    # a bag lying 30 tiles away: pick it up from far (no distance rule?)
    out = run.lua(f"local sq = getCell():getGridSquare({ax + 30},{ay},0) if sq then local it = sq:AddWorldInventoryItem('Base.Plank', 0.5, 0.5, 0) "
                  "emit('far=' .. it:getID()) else emit('far=none') end")
    far = lua_vals(out).get("far")
    run.event("far_item", out=out)
    if far and far != "none":
        go("pick item 30 tiles away", [{"item": -1, "source": container_world_item(ax + 30, ay, 0, int(far)), "destination": container_player(0)}], tx_id=8)
    # drop to a floor square 30 tiles away
    go("drop on floor 30 tiles away", [{"item": plank, "source": container_player(0), "destination": container_floor(ax + 30, ay, 0)}], tx_id=9)
    # a request that names a player slot that is not the sender's (slot 1)
    go("slot 1 inventory", [{"item": plank, "source": container_player(1), "destination": container_floor(sx, sy, sz)}], tx_id=10)
    run.event("items_log", lines=run.server_log_lines("nconsistent")[:20] + run.server_log_lines("Anti-cheat")[:10])


@register("vehicle")
def phase_vehicle(run: NetRun):
    """Vehicle enter, exit, seat switch; who owns the vehicle after; the enter distance rule. Run with --debug."""
    a, b = two_bots(run)
    ax, ay = int(a.x), int(a.y)
    out = run.lua(f"local sq = getCell():getGridSquare({ax + 4},{ay},0) local v = addVehicleDebug('Base.CarNormal', IsoDirections.N, nil, sq) "
                  "if v then emit('vid=' .. v:getId() .. ' x=' .. v:getX() .. ' y=' .. v:getY()) else emit('vid=none') end")
    run.event("vehicle", out=out)
    vid = lua_vals(out).get("vid")
    if not vid or vid == "none":
        return
    vid = int(vid)

    def vstate():
        o = run.lua(f"local v = getVehicleById({vid}) if not v then emit('gone') return end local d = v:getDriver() "
                    "emit('driver=' .. (d and d:getUsername() or 'none') .. ' engine=' .. tostring(v:isEngineRunning()) .. ' x=' .. string.format('%.2f', v:getX()) "
                    ".. ' y=' .. string.format('%.2f', v:getY()))")
        return o

    run.event("state0", out=vstate())
    time.sleep(3)    # let the vehicle sync to both bots
    run.event("types_seen_a", types=sorted({t for _, t, _ in run.taps["botA"] if t in (68, 69, 70, 71, 72, 73, 74, 76, 77, 78, 79, 80, 81, 82, 83)}))
    t0 = time.time()
    run.send(a, 81, {"vehicle": vid, "player": 0, "seat": 0})
    time.sleep(2)
    run.event("enter", out=vstate(), a=sorted({t for _, t, _ in run.since("botA", t0)} & set(range(68, 90))),
              b=sorted({t for _, t, _ in run.since("botB", t0)} & set(range(68, 90))))
    for ts, t, body in run.since("botB", t0, {81, 82, 83, 69, 70}):
        d, st = P.decode_body("s2c", t, body)
        run.event("b_got", type=t, status=st, len=len(body), body=d, hexhead=body[:40].hex())
    t0 = time.time()
    run.send(a, 82, {"vehicle": vid, "player": 0, "seat": 0})
    time.sleep(2)
    run.event("exit", out=vstate(), b=sorted({t for _, t, _ in run.since("botB", t0)} & set(range(68, 90))))
    # B enters seat 1 while A is not in the vehicle; then A tries seat 1 (occupied by B)
    place_far(run, b, 0, 0)
    t0 = time.time()
    run.send(b, 81, {"vehicle": vid, "player": 0, "seat": 1})
    time.sleep(2)
    run.event("b_seat1", out=vstate())
    run.send(a, 81, {"vehicle": vid, "player": 0, "seat": 1})
    time.sleep(2)
    run.event("a_seat1_occupied", out=vstate(), a_types=sorted({t for _, t, _ in run.since("botA", t0)} & set(range(68, 90))))
    run.send(b, 82, {"vehicle": vid, "player": 0, "seat": 1})
    time.sleep(1)
    # enter from far away
    for far in (5, 7.5, 12, 40):
        place_far(run, a, far - (a.x - ax), 0)
        time.sleep(2.5)
        t0 = time.time()
        run.send(a, 81, {"vehicle": vid, "player": 0, "seat": 0})
        time.sleep(2)
        run.event("enter_far", far=far, a_x=round(a.x - (ax + 4), 2), out=vstate())
        run.send(a, 82, {"vehicle": vid, "player": 0, "seat": 0})
        time.sleep(1)
    run.event("vehicle_log", lines=run.server_log_lines("Anti-cheat")[:12])


def chat_ids(run, name):
    """chat type -> chat id, from the join packets the bot received."""
    out = {}
    for ts, t, body in run.taps[name]:
        if t == 270:
            d, _ = P.decode_body("s2c", 270, body)
            out[d["chat_type"]] = d["chat"]
    return out


def chat_seen(run, name, t0):
    out = []
    for ts, t, body in run.since(name, t0, {273, 278}):
        d, st = P.decode_body("s2c", t, body)
        out.append({"t": round(ts - t0, 2), "type": t, "body": d})
    return out


@register("chat")
def phase_chat(run: NetRun):
    """Chat lines and slash commands: who receives them, what the server checks."""
    a, b = two_bots(run)
    ids_a, ids_b = chat_ids(run, "botA"), chat_ids(run, "botB")
    run.event("chat_ids", a=ids_a, b=ids_b)
    names = {"A": "botA", "B": "botB"}
    cases = [
        ("general", ids_a.get(0), "botA", "hello general"),
        ("say", ids_a.get(2), "botA", "hello say"),
        ("shout", ids_a.get(3), "botA", "hello shout"),
        ("wrong author", ids_a.get(0), "botB", "forged author"),
        ("unknown chat", 999, "botA", "nobody home"),
        ("server chat (not allowed)", ids_a.get(8), "botA", "to server chat"),
        ("admin chat (no member)", ids_a.get(7), "botA", "to admin chat"),
        ("empty", ids_a.get(0), "botA", ""),
        ("long", ids_a.get(0), "botA", "x" * 700),
    ]
    for label, cid, author, text in cases:
        if cid is None:
            run.event("chat", label=label, skipped=True)
            continue
        t0 = time.time()
        run.send(a, 272, {"chat": cid, "author": author, "text": text})
        time.sleep(1.5)
        run.event("chat", label=label, chat=cid, b_saw=chat_seen(run, "botB", t0), a_saw=chat_seen(run, "botA", t0), kicked=run.kicked(a))
    # far away: B 300 tiles away, say and general
    place_far(run, b, 300, 0)
    time.sleep(4)
    for label, cid in (("general far", ids_a.get(0)), ("say far", ids_a.get(2)), ("shout far", ids_a.get(3))):
        t0 = time.time()
        run.send(a, 272, {"chat": cid, "author": "botA", "text": label})
        time.sleep(1.5)
        run.event("chat", label=label, chat=cid, b_saw=chat_seen(run, "botB", t0), a_saw=chat_seen(run, "botA", t0))
    place_far(run, b, -300, 0)
    time.sleep(4)
    for cmd in ("/roll 6", "/players", "/nonsense", "/additem botA Base.Axe", "/servermsg hi", "/card"):
        t0 = time.time()
        run.send(a, 113, {"text": cmd})
        time.sleep(1.5)
        run.event("command", cmd=cmd, a_saw=chat_seen(run, "botA", t0), b_saw=chat_seen(run, "botB", t0), kicked=run.kicked(a))
    run.event("chat_log", lines=run.server_log_lines("Anti-cheat")[:10])


@register("passive")
def phase_passive(run: NetRun):
    """What a standing bot receives in its first minute, and the server options it was told at login."""
    t_start = time.time()
    a = run.add_bot("botA") if not run.bots else run.bots[0]
    t_world = time.time()
    time.sleep(70)
    opts = dict((k, v) for k, v in (a.details or {}).get("options", []))
    run.event("login_options", count=len(opts), sample={k: opts[k] for k in sorted(opts) if k.startswith("AntiCheat") or k in ("PVP", "SafetySystem", "PauseEmpty", "Open", "MaxPlayers", "SpeedLimit", "SafetyToggleTimer", "SafetyCooldownTimer", "SleepAllowed", "SleepNeeded", "DisableSafehouseWhenPlayerConnected", "AllowDestructionBySledgehammer", "SledgehammerOnly")})
    server_vals = {}
    for k in ("AntiCheatSafety", "AntiCheatSpeed", "AntiCheatNoClip", "AntiCheatHit", "AntiCheatPacketException", "AntiCheatPermission",
              "AntiCheatXP", "AntiCheatSafeHouse", "AntiCheatPlayer", "AntiCheatChecksum", "SpeedLimit", "PVP", "SafetySystem"):
        out = run.lua(f"emit('v=' .. tostring(getServerOptions():getOption('{k}')))")
        server_vals[k] = lua_vals(out).get("v")
    run.event("server_options", values=server_vals, in_login_options={k: opts.get(k) for k in server_vals})
    by_type = {}
    for ts, t, body in run.taps["botA"]:
        by_type.setdefault(t, []).append(ts - t_world)
    table = {}
    for t, times in sorted(by_type.items()):
        gaps = sorted(b - a_ for a_, b in zip(times, times[1:]))
        table[t] = {"n": len(times), "first": round(times[0], 2), "median_gap": round(gaps[len(gaps) // 2], 2) if gaps else None}
    run.event("passive_table", since_world_s=round(time.time() - t_world, 1), table=table)


def walk_bot(bot, dx, dy, speed=12.0):
    bot.walk_speed = speed
    bot.walk_to_and_wait(bot.x + dx, bot.y + dy, timeout=40, radius=1.0)
    bot.stand()
    bot.walk_speed = 1.6


@register("chat2")
def phase_chat2(run: NetRun):
    """Chat ranges by distance, the general chat's extra byte, a whisper chat."""
    a, b = two_bots(run)
    ids = chat_ids(run, "botA")
    opts = dict(a.details.get("options", []))
    run.event("chat_options", ids=ids, streams=opts.get("ChatStreams"), others={k: v for k, v in opts.items() if "hat" in k})
    t0 = time.time()
    run.send(a, 272, {"chat": ids[0], "author": "botA", "text": "general hello", "_tail": "00"})
    time.sleep(1.5)
    run.event("general", b_saw=chat_seen(run, "botB", t0), a_saw=chat_seen(run, "botA", t0))
    x0 = b.x
    done = 3
    for target in (10, 20, 30, 45, 60, 80, 120):
        walk_bot(b, target - (b.x - a.x), 0)
        time.sleep(2.5)
        row = {"dist": round(b.x - a.x, 1)}
        for name, cid, tail in (("say", ids[2], ""), ("shout", ids[3], ""), ("general", ids[0], "00")):
            t0 = time.time()
            body = {"chat": cid, "author": "botA", "text": f"{name} at {target}"}
            if tail:
                body["_tail"] = tail
            run.send(a, 272, body)
            time.sleep(1.2)
            row[name] = len(chat_seen(run, "botB", t0))
        run.event("chat_range", **row, kicked=run.kicked(b))
    walk_bot(b, -(b.x - a.x) + 3, 0)
    time.sleep(3)
    t0 = time.time()
    run.send(a, 274, {"author": "botA", "destination": "botB"})
    time.sleep(2)
    joins = [(t, P.decode_body("s2c", t, body)[0]) for ts, t, body in run.since("botB", t0, {270, 275})]
    run.event("whisper_joined", b_saw=joins, a_saw=[(t, P.decode_body("s2c", t, body)[0]) for ts, t, body in run.since("botA", t0, {270, 275})])
    wid = None
    for t, d in joins:
        if t == 270 and d["chat_type"] == 1:
            wid = d["chat"]
    if wid is not None:
        t0 = time.time()
        run.send(a, 272, {"chat": wid, "author": "botA", "text": "psst"})
        time.sleep(1.5)
        run.event("whisper_msg", b_saw=chat_seen(run, "botB", t0))
    t0 = time.time()
    run.send(a, 274, {"author": "botA", "destination": "nobody"})
    time.sleep(1.5)
    run.event("whisper_missing", a_saw=chat_seen(run, "botA", t0), a_types=sorted({t for _, t, _ in run.since("botA", t0)}))


@register("equip")
def phase_equip(run: NetRun):
    """The equip packet: what the server believes is in the hands afterwards."""
    a, b = two_bots(run)
    bat, _ = give_item(run, "botA", "Base.BaseballBat")
    axe, _ = give_item(run, "botA", "Base.Axe")
    b_axe, _ = give_item(run, "botB", "Base.Axe")

    def hands():
        o = run.lua(LUA_P + "local p = pl('botA') local a = p:getPrimaryHandItem() local b = p:getSecondaryHandItem() "
                    "emit('primary=' .. (a and a:getFullType() or 'none') .. ' secondary=' .. (b and b:getFullType() or 'none'))")
        return o

    run.event("hands0", out=hands())
    for label, prim, sec in (("bat", bat, -1), ("axe two hands", axe, axe), ("empty", -1, -1), ("other player's axe", b_axe, -1), ("missing id", 424242, -1)):
        t0 = time.time()
        run.send(a, 19, {"player": 0, "primary": prim, "secondary": sec})
        time.sleep(1.5)
        run.event("equip", label=label, hands=hands(), b_types=sorted({t for _, t, _ in run.since("botB", t0)} & {19}),
                  b_saw=[P.decode_body("s2c", 19, body)[0] for _, t, body in run.since("botB", t0, {19})], kicked=run.kicked(a))


@register("capability")
def phase_capability(run: NetRun):
    """Packets a plain player may not send: the teleport packet."""
    a = run.bots[0] if run.bots else run.add_bot("botA")
    time.sleep(3)
    a.online_id = int(player_state(run, "botA")["id"])
    x0 = a.x
    t0 = time.time()
    run.send(a, 223, {"player": a.online_id, "x": a.x + 30.0, "y": a.y, "z": 0.0})
    time.sleep(3)
    st = player_state(run, "botA")
    run.event("teleport_sent", server_x_minus_client=round(float(st.get("x", "nan")) - x0, 2) if st.get("x") else None, kicked=run.kicked(a), phase=a.phase,
              closed=a.closed_reason, a_types=sorted({t for _, t, _ in run.since("botA", t0)}))
    run.event("capability_log", lines=run.server_log_lines("Anti-cheat")[:6])


@register("target")
def phase_target(run: NetRun):
    """A zombie's owner reports a bite on the OTHER player (close enough: distance rule passes)."""
    a = run.bots[0] if run.bots else run.add_bot("botA")
    b = run.add_bot("botB")
    place_far(run, b, 5, 0)
    time.sleep(3)
    for bot, name in ((a, "botA"), (b, "botB")):
        bot.online_id = int(player_state(run, name)["id"])
    zid = spawn_zombie_at(run, int(a.x) - 1, int(a.y))
    time.sleep(3)
    own = run.lua("local zl = getCell():getZombieList() for i = 0, zl:size() - 1 do local z = zl:get(i) if z:getOnlineID() == %d then "
                  "local o = z:getOwnerPlayer() emit('owner=' .. (o and o:getUsername() or 'none')) end end" % zid)
    run.event("zombie", zid=zid, owner=own)
    heal(run, "botB")
    run.send(a, ZOMBIE_HIT_PLAYER, zombie_bite_packet(zid, b.online_id, 3, 2))
    time.sleep(2)
    run.event("target_other", hp_b=player_state(run, "botB").get("hp"), kicked=run.kicked(a), parts=bite_outcome(body_parts(run, "botB")))
    run.event("target_log", lines=run.server_log_lines("Anti-cheat")[:4])
