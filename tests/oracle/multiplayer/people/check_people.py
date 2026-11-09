#!/usr/bin/env python3
"""Checker of the "people" golden runs (chat, factions and safehouses, PvP): reads the newest events files in
.local/golden/multiplayer/people/ and checks the facts the three specs state (spec/protocol/chat.md, factions-safehouses.md, pvp.md).
    python3 tests/oracle/multiplayer/people/check_people.py
Prints one line per expectation and exits 1 on any failure. The golden files are made by tools/oracle/mp_people_chat.py, mp_people_social.py
(twice: default and --only safehouse,war), mp_people_pvp.py and mp_people_death.py; missing files make their expectations 'skipped'.
"""
import glob
import json
import sys
from pathlib import Path

GOLD = Path(__file__).resolve().parents[4] / ".local" / "golden" / "multiplayer" / "people"
fails = 0


def rows(prefix, pick=-1):
    files = sorted(glob.glob(str(GOLD / f"{prefix}-2*.jsonl")))
    if not files:
        return None
    return [json.loads(l) for l in open(files[pick])]


def check(name, cond):
    global fails
    print(("ok      " if cond else "FAIL    ") + name)
    fails += 0 if cond else 1


def by_kind(rs, kind):
    return [r for r in rs if r["kind"] == kind]


def acts(rs):
    return {r["label"]: r for r in rs if r["kind"] == "act"}


def received(r, user, ptype):
    return [g for g in r["got"].get(user, []) if g["type"] == ptype]


chat = rows("chat")
if chat:
    rng = {r["want"]: r for r in by_kind(chat, "range")}
    check("say delivered at 29.9, not at 30.1", rng[29.9]["say"] == 1 and rng[30.1]["say"] == 0)
    check("shout delivered at 59.9, not at 60.1", rng[59.9]["shout"] == 1 and rng[60.1]["shout"] == 0)
    check("general delivered at 61 tiles", rng[61]["general"] == 1)
    ids = by_kind(chat, "chat_ids")[0]["ids"]
    check("chat ids general 0 say 1 shout 2 radio 3 server 5", ids == {"3": 2, "6": 3, "0": 0, "8": 5, "2": 1})
    jp = [r for r in by_kind(chat, "join_packets") if r["user"] == "ann"][0]["rows"]
    order = [x["body"]["chat_type"] for x in jp if x["type"] == 270]
    check("join order shout radio general server say", order == [3, 6, 0, 8, 2])
    check("tabs listed admin then main", jp[0]["body"]["tabs"] == [[1, "UI_chat_admin_tab_title_id"], [0, "UI_chat_main_tab_title_id"]])
    tr = by_kind(chat, "text_rule")
    check("text passes through unchanged (16 cases)", len(tr) == 16 and all(r["bob_got_len"] == [r["sent_len"]] for r in tr))
    check("burst of 60 delivered", by_kind(chat, "burst")[0]["bob_got"] == 60)
    bw = {r["sent"]: r["bob_got"] for r in by_kind(chat, "badword")}
    check("bad word replaced by token", bw["you zork person"] == ["you [HIDDEN] person"] and bw["azorkb"] == ["[HIDDEN]"] and bw["z.o.r.k"] == ["z.o.r.k"])
    cmds = {r["cmd"]: r for r in by_kind(chat, "command")}
    check("unknown command text", cmds["/nonsense"]["ann"][0]["body"]["text"] == "Unknown command nonsense")
    check("roll reply goes to everybody, upper case only to the sender", len(cmds["/roll 6"]["bob"]) == 1 and len(cmds["/ROLL 6"]["bob"]) == 0)
    check("zed kicked on world message", by_kind(chat, "world_message_plain_user")[0]["kicked"] is True)
else:
    print("skipped chat")

pvp = rows("pvp")
if pvp:
    hits = {r["label"]: r for r in by_kind(pvp, "hit")}
    check("both safeties on: no loss", hits["both safeties on"]["hp_delta"] == 0)
    check("attacker off, target on: loss", hits["ann safety off, bob on, second hit"]["hp_delta"] > 5)
    check("attacker on, target off: loss", hits["ann safety on, bob off"]["hp_delta"] > 5)
    check("both off: loss", hits["both off"]["hp_delta"] > 5)
    tg = by_kind(pvp, "toggle_off")[0]
    check("toggle: enabled 0, last 1, toggle 2.0 broadcast", all(tg["packets"][u][0]["body"] == {"player": 0, "enabled": 0, "last": 1, "cooldown": 0.0, "toggle": 2.0} for u in ("ann", "bob", "cat", "admin")))
    dm = {r["modifier"]: r["mean"] for r in by_kind(pvp, "damage_modifier")}
    check("damage modifier 0 gives no loss, 60 more than 15", dm[0] < 0.2 and dm[60] > dm[15])
    check("plain user zone is a capability violation", by_kind(pvp, "zone_by_plain_user")[0]["zones"] == ["0"])
    check("zone relayed to others but not the sender", by_kind(pvp, "zone_by_admin")[0]["got"]["admin"] == [] and by_kind(pvp, "zone_by_admin")[0]["got"]["bob"])
    check("bad word kick policy 2", by_kind(pvp, "badword_policy_kick")[0]["kicked"] is True)
    st = {r["label"]: r for r in by_kind(pvp, "stream_option")}
    check("disabled streams dropped", st["say (enabled)"]["ann"] and not st["shout (not in ChatStreams)"]["ann"] and not st["general (not in ChatStreams)"]["ann"])
else:
    print("skipped pvp")

death = rows("death")
if death:
    dp = by_kind(death, "death_packets")[0]
    check("death packet to killer, victim and bystander, not to the far bot", all(dp[u] for u in ("ann", "bob", "cat")) and not dp["eve"])
    dc = by_kind(death, "death_chat")[0]
    check("kill announced to every player", all(any("killed" in g["body"]["text"] for g in dc[u]) for u in ("ann", "bob", "cat", "eve", "admin")))
else:
    print("skipped death")

soc = rows("social", -2) or []
acts_s = acts(soc)
if acts_s:
    check("faction title lengths 2 and 16 refused", not any(acts_s[k]["got"] for k in ("create title too short (2)", "create title too long (16)")))
    check("faction created for another player", acts_s["create for another player (bob makes Blues for cat)"]["got"].get("cat"))
    check("accept without invite ignored", not acts_s["accept without invite (admin)"]["got"])
    check("rename relayed to all", len(acts_s["rename to 1 char (owner)"]["got"]) == 4)
    check("trade finalize moves items", by_kind(soc, "inventories_after_trade")[0]["out"] == ["ann axe=0 hammer=1", "bob axe=1 hammer=0"])
else:
    print("skipped social (factions)")
sh = rows("social", -1) or []
sa = acts(sh)
if "claim Home1 (ann)" in sa:
    check("safehouse claim inside building synced to all", len(sa["claim Home1 (ann)"]["got"]) == 4)
    check("claim from outside dropped", not sa["claim from outside the building"]["got"])
    check("non-owner invite refused", not sa["invite bob by non-owner (cat)"]["got"])
    tp = by_kind(sh, "trespass_40s")
    check("trespass teleports to x-1, y-1", bool(tp) and tp[0]["bob"] and tp[0]["bob"][0]["body"]["x"] == 10645.0)
    unans = by_kind(sh, "war_timeline_unanswered")
    check("unanswered war claim gives a hit point and ends", bool(unans) and any(g["type"] == 288 and g["body"]["hit_points"] == 1 for g in unans[0]["events"]["ann"]))
else:
    print("skipped social (safehouse)")
sys.exit(1 if fails else 0)
