#!/usr/bin/env python3
"""Player death experiment (spec/protocol/pvp.md P8, P9): a player kills another with head hits; who receives the death packet (22), the
announcements in the server chat and the admin chat, the PVP log. Run: python3 tools/oracle/mp_people_death.py [--port 27628].
Results: .local/golden/multiplayer/people/death-*.jsonl. Debug server, AnnounceDeath on. Bots: ann (killer), bob (victim), cat (near), eve (120 tiles away), admin.
"""
import argparse
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mp_people_common import *  # noqa: F401,F403,E402
from mp_run import MpRun  # noqa: E402
import net_run  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=27628)
    args = ap.parse_args()
    log = Log("death")
    with MpRun(args.port, ini=["AnnounceDeath=true"], debug=True) as run:
        bots = {u: run.bot(u) for u in ("ann", "bob", "cat", "eve")}
        bots["admin"] = run.admin_bot()
        users = list(bots)
        ids = {u: player_id(run, u) for u in users}
        ax, ay, az = where(run, "ann")
        bots["bob"]._set_position(ax + 1.2, ay, az)
        bots["cat"]._set_position(ax + 5, ay + 3, az)
        bots["admin"]._set_position(ax - 5, ay + 3, az)
        # eve walks 120 tiles away
        walk(bots["eve"], 120, 0)
        time.sleep(3)
        bat = give(run, "ann", "Base.BaseballBat")
        for u in ("ann", "bob"):
            run.lua(LUA_P + f"local p = pl('{u}') p:getSafety():setEnabled(false) p:getSafety():setLast(false) p:getSafety():setCooldown(0) p:getSafety():setToggle(0) emit('safety off')")
        run.console("changeoption PVPMeleeDamageModifier 500", wait=1.0)
        log("setup", ids=ids, positions={u: where(run, u) for u in users})
        t0 = time.time()
        series = []
        for i in range(40):
            h = net_run.lua_vals(run.lua(LUA_P + "local p = pl('bob') emit(string.format('hp=%.3f dead=%s', p:getBodyDamage():getOverallBodyHealth(), tostring(p:isDead())))"))
            series.append(h.get("hp"))
            if h.get("dead") == "true":
                break
            run.send(bots["ann"], 152, net_run.hit_player_packet(0, bat, ids["ann"], ids["bob"], 50.0, hits=[net_run.hit_entry(50.0, head=1)]))
            time.sleep(1.2)
        time.sleep(4)
        log("death_run", hp_series=series, seconds=round(time.time() - t0, 1))
        log("death_packets", **{u: seen(run, u, t0, {22, 53}) for u in users})
        log("death_chat", **{u: [g for g in seen(run, u, t0, {273}) if "Anti-cheat" not in str(g["body"].get("text"))] for u in users})
        log("pvp_229_last", admin=seen(run, "admin", t0, {229})[-1:] )
        log("types_bob_after", types=types_since(run, "bob", t0))
        log("server_log", lines=[ln for ln in run.server_log_lines("") if "killed" in ln or "Kill" in ln or "died" in ln or "is dead" in ln][-6:])
        log("trade_cancel_check", note="no trade open")
        log("done", run_id=run.run_id)


if __name__ == "__main__":
    main()
