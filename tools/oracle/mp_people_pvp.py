#!/usr/bin/env python3
"""PvP experiments on the stock dedicated server (spec/protocol/pvp.md): the safety switch and its timers, which player-versus-player hits are
accepted (safety, faction, non-PvP zone), damage by weapon modifier, what the victim and a bystander receive, the PVP log, death, the medical body-part packets.
Run: python3 tools/oracle/mp_people_pvp.py [--port 27626]. Results: .local/golden/multiplayer/people/pvp-*.jsonl.
Server in debug mode (a rejected hit is logged and dropped, nobody is kicked); ini: AnnounceDeath=true plus a stream and bad-word set for the chat options.
Bots: ann (attacker), bob (victim), cat (bystander next to them), eve (far away), the admin account.
"""
import argparse
import os
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mp_people_common import *  # noqa: F401,F403,E402
from mp_run import MpRun  # noqa: E402
import net_run  # noqa: E402
import packets as P  # noqa: E402

SCRATCH = Path(os.environ.get("MP_SCRATCH", "/tmp/claude-1000/-home-user-Desktop-horse-pzr/2f2e5ce2-0694-444d-90f7-cd9af2880896/scratchpad"))
HEALTH_LUA = LUA_P + ("local p = pl('%s') local bd = p:getBodyDamage() emit(string.format('hp=%%.3f dead=%%s safety=%%s last=%%s cd=%%.2f tg=%%.2f', "
                      "bd:getOverallBodyHealth(), tostring(p:isDead()), tostring(p:getSafety():isEnabled()), tostring(p:getSafety():isLast()), "
                      "p:getSafety():getCooldown(), p:getSafety():getToggle()))")


def hp(run, name):
    out = run.lua(HEALTH_LUA % name)
    d = net_run.lua_vals(out)
    return d


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=27626)
    args = ap.parse_args()
    log = Log("pvp")
    SCRATCH.mkdir(parents=True, exist_ok=True)
    bad = SCRATCH / "badwords.txt"
    bad.write_text("zork\nblargh\n")
    ini = ["AnnounceDeath=true", "ChatStreams=s,w,sh,f,a", f"BadWordListFile={bad}", "BadWordPolicy=2"]
    with MpRun(args.port, ini=ini, debug=True) as run:
        t_start = time.time()
        bots = {}
        for u in ("ann", "bob", "cat"):
            bots[u] = run.bot(u)
        bots["admin"] = run.admin_bot()
        ann, bob, cat, adm = bots["ann"], bots["bob"], bots["cat"], bots["admin"]
        users = ["ann", "bob", "cat", "admin"]
        ids = {u: player_id(run, u) for u in users}
        log("online_ids", ids=ids)
        # safety packets at join
        for u in users:
            log("safety_at_join", user=u, rows=[dec("s2c", 23, b) | {"dt": round(ts - run.taps[u][0][0], 2)} for ts, t, b in run.taps[u] if t == 23])
        ax, ay, az = where(run, "ann")
        bob._set_position(ax + 1.2, ay, az)
        cat._set_position(ax + 5, ay + 3, az)
        adm._set_position(ax - 5, ay + 3, az)
        time.sleep(3)
        bat = give(run, "ann", "Base.BaseballBat")
        pistol = give(run, "ann", "Base.Pistol")
        log("weapons", bat=bat, pistol=pistol, positions={u: where(run, u) for u in users})

        def hit(weapon=None, damage=10.0, victim="bob", wait=1.4, atk="ann", **over):
            """ann reports one melee hit on `victim`; returns what each bot received and the victim's health change."""
            w = weapon if weapon is not None else bat
            before = hp(run, victim)
            t0 = time.time()
            body = net_run.hit_player_packet(0, w, ids[atk], ids[victim], damage, **over)
            run.send(bots[atk], 152, body)
            time.sleep(wait)
            after = hp(run, victim)
            got = {u: types_since(run, u, t0) for u in users}
            return t0, before, after, got

        def report(label, **kw):
            t0, before, after, got = hit(**kw)
            log("hit", label=label, hp_before=before.get("hp"), hp_after=after.get("hp"), hp_delta=round(float(before.get("hp", 0)) - float(after.get("hp", 0)), 3),
                ann_state=hp(run, "ann"), types_by_user={u: {t: n for t, n in g.items() if t in (152, 23, 167, 169, 170, 171, 168, 22, 229, 273)} for u, g in got.items()},
                anti=run.server_log_lines("Anti-cheat")[-1:])
            return t0

        # ------------------------------------------------------------------------------------ safety switch and hits
        def toggle(who, wait=0.5):
            t0 = time.time()
            run.send(bots[who], 23, {"player": 0, "enabled": 1, "last": 1, "cooldown": 0.0, "toggle": 0.0})
            time.sleep(wait)
            return t0

        def ensure_safety(who, want):
            """Bring `who`'s safety to `want` (True = on) using real toggles; waits out the timers. Returns the final state."""
            for _ in range(6):
                st = hp(run, who)
                on = st["safety"] == "true"
                busy = float(st["cd"]) > 0 or float(st["tg"]) > 0
                if on == want and not busy:
                    return st
                if busy:
                    time.sleep(max(float(st["cd"]) + float(st["tg"]), 0.5) + 0.3)
                    continue
                if on != want:
                    toggle(who, 0.4)
                    if want:
                        time.sleep(2.6)
            return hp(run, who)

        log("state0", ann=hp(run, "ann"), bob=hp(run, "bob"))
        report("both safeties on", damage=10.0)
        t0 = toggle("ann", 0.3)
        log("toggle_off", state_at_0_3s=hp(run, "ann"), packets={u: seen(run, u, t0, {23}) for u in users})
        t1 = toggle("ann", 0.2)
        log("toggle_again_inside_timer", state=hp(run, "ann"), packets_to_ann=seen(run, "ann", t1, {23}))
        time.sleep(2.2)
        log("toggle_off_after_2_5s", state=hp(run, "ann"))
        report("ann safety off, bob on", damage=10.0)
        log("after_hit_state", ann=hp(run, "ann"))
        t1 = toggle("ann", 0.3)
        log("toggle_during_cooldown", state=hp(run, "ann"), packets_to_ann=seen(run, "ann", t1, {23}))
        time.sleep(3.5)
        log("after_cooldown", state=hp(run, "ann"))
        report("ann safety off, bob on, second hit", damage=10.0)
        report("third hit quickly", damage=10.0, wait=0.4)
        log("cooldown_accumulates", ann=hp(run, "ann"))
        time.sleep(8)
        t1 = toggle("ann", 0.3)
        log("toggle_on", state_at_0_3s=hp(run, "ann"), packets=seen(run, "ann", t1, {23}))
        time.sleep(2.4)
        log("toggle_on_2_7s", state=hp(run, "ann"))
        # matrix: wielder ann, target bob, each combination of the two safeties
        for a_on, b_on in ((True, False), (False, True), (False, False), (True, True)):
            log("set", ann=ensure_safety("ann", a_on), bob=ensure_safety("bob", b_on))
            report(f"matrix ann safety {'on' if a_on else 'off'}, bob safety {'on' if b_on else 'off'}", damage=10.0)
            time.sleep(1.0)
            run.lua(LUA_P + "local p = pl('bob') p:getBodyDamage():RestoreToFullHealth() emit('restored')")
        ensure_safety("ann", False); ensure_safety("bob", False)

        # weapons: ranged between players
        report("pistol hit at 1.2 tiles (no ammunition loaded)", weapon=pistol, damage=10.0)

        # damage modifier at run time
        for mod in (0, 15, 30, 60):
            out = run.console(f"changeoption PVPMeleeDamageModifier {mod}", wait=1.0)
            deltas = []
            for _ in range(6):
                t0, before, after, got = hit(damage=10.0, wait=0.7)
                deltas.append(round(float(before["hp"]) - float(after["hp"]), 2))
                run.lua(LUA_P + "local p = pl('bob') p:getBodyDamage():RestoreToFullHealth() emit('restored')")
                time.sleep(0.4)
            log("damage_modifier", modifier=mod, console=out[:2], deltas=deltas, mean=round(sum(deltas) / len(deltas), 2))
            time.sleep(1.0)
        run.console("changeoption PVPMeleeDamageModifier 30", wait=1.0)

        # ------------------------------------------------------------------------------------ the PVP and SafetySystem switches at run time
        t0 = time.time()
        out = run.console("changeoption PVP false", wait=2.5)
        log("option_pvp_false", console=out[:2], states={u: hp(run, u) for u in ("ann", "bob")}, packets23={u: len(seen(run, u, t0, {23})) for u in users})
        report("PVP=false", damage=10.0)
        t0 = time.time()
        out = run.console("changeoption PVP true", wait=2.0)
        out2 = run.console("changeoption SafetySystem false", wait=2.5)
        log("option_safetysystem_false", states={u: hp(run, u) for u in ("ann", "bob")}, packets23={u: len(seen(run, u, t0, {23})) for u in users})
        report("SafetySystem=false", damage=10.0)
        t1 = toggle("ann", 0.5)
        log("toggle_with_safetysystem_false", state=hp(run, "ann"), packets=seen(run, "ann", t1, {23}))
        run.console("changeoption SafetySystem true", wait=2.0)
        time.sleep(1)
        for u in ("ann", "bob"):
            run.lua(LUA_P + f"local p = pl('{u}') p:getSafety():setEnabled(false) p:getSafety():setLast(false) p:getSafety():setCooldown(0) p:getSafety():setToggle(0) emit('reset')")

        # ------------------------------------------------------------------------------------ faction members
        t0 = time.time()
        run.send(ann, 252, {"title": "Duo", "username": "ann"}); time.sleep(1)
        run.send(ann, 245, {"faction": "Duo", "host": "ann", "invited": "bob"}); time.sleep(1)
        run.send(bob, 246, {"faction": "Duo", "host": "ann", "invited": "bob", "accepted": 1}); time.sleep(1.5)
        log("faction_made", fac=run.lua("local fs = Faction.getFactions() for i = 0, fs:size() - 1 do emit(fs:get(i):getName() .. ' ' .. fs:get(i):getOwner()) end"))
        report("faction members, melee, neither has faction PvP", damage=10.0)
        run.send(ann, 254, {"player": 0, "show_tag": 0, "faction_pvp": 1}); time.sleep(1.2)
        report("faction members, melee, wielder faction PvP on", damage=10.0)
        run.send(ann, 254, {"player": 0, "show_tag": 0, "faction_pvp": 0}); time.sleep(0.5)
        run.send(bob, 254, {"player": 0, "show_tag": 0, "faction_pvp": 1}); time.sleep(1.2)
        report("faction members, melee, target faction PvP on", damage=10.0)
        report("faction members, pistol, both faction PvP on", weapon=pistol, damage=10.0)
        run.send(bob, 247, {"faction": "Duo", "username": "bob"}); time.sleep(1)
        run.send(ann, 251, {"faction": "Duo"}); time.sleep(1)

        # ------------------------------------------------------------------------------------ non-PvP zone
        zx, zy = int(bob.x) - 3, int(bob.y) - 3
        t0 = time.time()
        run.send(cat, 195, {"x": zx, "y": zy, "x2": zx + 6, "y2": zy + 6, "size": 12, "title": "PlainUserZone", "remove": 0})
        time.sleep(1.5)
        log("zone_by_plain_user", zones=run.lua("emit(tostring(NonPvpZone.getAllZones():size()))"), kicked=bool(run.kicked(cat)), anti=run.server_log_lines("Anti-cheat")[-2:])
        t0 = time.time()
        run.send(adm, 195, {"x": zx, "y": zy, "x2": zx + 6, "y2": zy + 6, "size": 12, "title": "ZoneA", "remove": 0})
        time.sleep(2)
        log("zone_by_admin", got={u: seen(run, u, t0, {195}) for u in users}, zones=run.lua("emit(tostring(NonPvpZone.getAllZones():size()))"),
            safeties={u: hp(run, u) for u in ("ann", "bob")}, packets23={u: seen(run, u, t0, {23}) for u in ("ann", "bob")})
        report("target inside a non-PvP zone, wielder outside", damage=10.0)
        t1 = toggle("bob", 0.5)
        log("toggle_inside_zone", state=hp(run, "bob"), packets=seen(run, "bob", t1, {23}))
        t0 = time.time()
        bob._set_position(zx + 10, zy, az); time.sleep(3)
        log("left_zone", bob=hp(run, "bob"), packets23=seen(run, "bob", t0, {23}))
        report("target just left the zone", damage=10.0, wait=1.0)
        time.sleep(2.5)
        bob._set_position(zx + 1.2, zy + 1, az); time.sleep(2)
        ann._set_position(zx + 8, zy + 1, az); time.sleep(2.5)
        report("wielder in zone? (ann outside, bob in) again", damage=10.0)
        t0 = time.time()
        run.send(adm, 195, {"x": zx, "y": zy, "x2": zx + 6, "y2": zy + 6, "size": 12, "title": "ZoneA", "remove": 1}); time.sleep(1.5)
        log("zone_removed", got={u: seen(run, u, t0, {195}) for u in users}, zones=run.lua("emit(tostring(NonPvpZone.getAllZones():size()))"))
        run.send(adm, 195, {"x": zx, "y": zy, "x2": zx + 6, "y2": zy + 6, "size": 12, "title": "ZoneB", "remove": 0}); time.sleep(1.5)
        ann._set_position(ax, ay, az); bob._set_position(ax + 1.2, ay, az); time.sleep(3)

        # ------------------------------------------------------------------------------------ the PVP log
        t0 = time.time()
        run.send(adm, 229, {"clear": 0, "has_list": 0, "events": []})
        time.sleep(1.5)
        log("pvp_events_request", admin=seen(run, "admin", t0, {229}))
        t0 = time.time()
        run.send(ann, 229, {"clear": 0, "has_list": 0, "events": []})
        time.sleep(1.5)
        log("pvp_events_plain_user", ann=seen(run, "ann", t0, {229}), kicked=bool(run.kicked(ann)), anti=run.server_log_lines("Anti-cheat")[-1:])
        t0 = time.time()
        report("a hit while the admin watches", damage=10.0)
        log("pvp_log_push", admin_229=seen(run, "admin", t0, {229}), admin_chat=seen(run, "admin", t0, {273}), cat_chat=seen(run, "cat", t0, {273}))
        t0 = time.time()
        run.send(adm, 229, {"clear": 1, "has_list": 0, "events": []})
        time.sleep(1.5)
        log("pvp_events_clear", admin=seen(run, "admin", t0, {229}))

        # ------------------------------------------------------------------------------------ medical / body part packets
        t0 = time.time()
        run.lua(LUA_P + "local p = pl('bob') local bd = p:getBodyDamage() syncBodyPart(bd:getBodyParts():get(0), 1) syncBodyPart(bd:getBodyParts():get(2), 3) "
                "syncBodyPart(bd:getBodyParts():get(1), 2199023255551) emit('synced')")
        time.sleep(2)
        log("body_part_sync", bob=seen(run, "bob", t0, {298}), ann=seen(run, "ann", t0, {298}))

        # ------------------------------------------------------------------------------------ death
        t0 = time.time()
        run.console("changeoption PVPMeleeDamageModifier 500", wait=1.0)
        rows = []
        for i in range(30):
            h = hp(run, "bob")
            if h.get("dead") == "true":
                break
            run.send(ann, 152, net_run.hit_player_packet(0, bat, ids["ann"], ids["bob"], 50.0, hits=[net_run.hit_entry(50.0, head=1)]))
            time.sleep(1.0)
            rows.append(h.get("hp"))
        time.sleep(3)
        log("death_run", hp_series=rows, bob=hp(run, "bob"))
        log("death_packets", ann=seen(run, "ann", t0, {22, 53}), cat=seen(run, "cat", t0, {22, 53}), bob=seen(run, "bob", t0, {22, 53}),
            admin=seen(run, "admin", t0, {22, 53}), eve=None)
        log("death_chat", ann=seen(run, "ann", t0, {273}), admin=seen(run, "admin", t0, {273}), cat=seen(run, "cat", t0, {273}))
        log("death_server_log", lines=[ln for ln in run.server_log_lines("") if "killed" in ln or "died" in ln or "Kill" in ln][-5:])
        log("types_after_death_bob", types=types_since(run, "bob", t0))

        # ------------------------------------------------------------------------------------ chat options of this run (ChatStreams, BadWordPolicy=2)
        chat_ids = {}
        for ts, t, body in run.taps["cat"]:
            if t == 270:
                d = dec("s2c", 270, body)
                chat_ids[d["chat_type"]] = d["chat"]
        for label, cid, tail in (("say (enabled)", chat_ids.get(2), None), ("shout (not in ChatStreams)", chat_ids.get(3), None),
                                 ("general (not in ChatStreams)", chat_ids.get(0), "00")):
            t0 = time.time()
            run.send(cat, 272, {"chat": cid, "author": "cat", "text": label, **({"_tail": tail} if tail else {})})
            time.sleep(1.2)
            log("stream_option", label=label, ann=seen(run, "ann", t0, {273}), kicked=bool(run.kicked(cat)))
        t0 = time.time()
        run.send(cat, 272, {"chat": chat_ids[2], "author": "cat", "text": "you zork person"})
        time.sleep(2.0)
        log("badword_policy_kick", kicked=bool(run.kicked(cat)), cat_types=types_since(run, "cat", t0), ann=seen(run, "ann", t0, {273}))
        log("done", seconds=round(time.time() - t_start, 1), run_id=run.run_id)


if __name__ == "__main__":
    main()
