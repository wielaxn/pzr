#!/usr/bin/env python3
"""Checks spec/sim/doors-windows.md and spec/sim/containers-moveables.md against the oracle: model_doors.py and model_containers.py against the golden runs of
tests/oracle/doors_containers/ (probes dc_d2, dc_s3, dc_s5) and of the case file tests/sim/cases/doors_containers/all.jsonl (run dc_cases). Prints the agreement per rule.
  tests/oracle/doors_containers/run_cases.sh dc_cases
  tests/oracle/doors_containers/run.sh dc_d2 27852 probes/lib.lua probes/z0_spawn.lua probes/d2_barricade.lua      (and the other sessions of the provenance entry)
  python3 tests/oracle/sim/check_doors_containers.py [--show N]"""
import argparse, json, math, sys
from collections import Counter, defaultdict
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "doors_containers"))
import simcheck
import model_doors as D
import model_containers as M
from show import rows
from simcheck import f32

ROOT = simcheck.ROOT
SLIM = ROOT / ".local" / "scratch" / "dc" / "sprites_slim.jsonl"


class Tally:
    def __init__(self, show):
        self.ok, self.bad, self.why, self.show = Counter(), Counter(), defaultdict(list), show

    def check(self, rule, cond, what=""):
        if cond:
            self.ok[rule] += 1
        else:
            self.bad[rule] += 1
            self.why[rule].append(what)

    def report(self):
        ok = bad = 0
        for rule in sorted(set(self.ok) | set(self.bad)):
            n = self.ok[rule] + self.bad[rule]
            ok += self.ok[rule]; bad += self.bad[rule]
            print(f"  {rule:44s} {self.ok[rule]:5d} of {n:5d} agree" + ("" if not self.bad[rule] else f"   ({self.bad[rule]} differ)"))
            for w in self.why[rule][: self.show]:
                print(f"      {w}")
        print(f"TOTAL {ok} of {ok + bad} agree, {bad} differ")
        return bad


def tiles():
    return {r["name"]: r for r in (json.loads(l) for l in SLIM.read_text().splitlines())}


def close(a, b, tol=1e-6):
    return isinstance(a, (int, float)) and isinstance(b, (int, float)) and abs(a - b) <= tol


def probe_barricades(t):
    """B1 to B4 from the probe run dc_d2 (one barricade built plank by plank and the like)."""
    for r in rows("dc_d2"):
        k = r.get("kind")
        if k == "bar_plank":
            b = D.Barricade()
            for _ in range(r["k"]):
                b.add_plank(10, r["lvl"])
            want = [b.hp, b.max_hp, b.planks, b.can_add_plank]
            got = [r["b_hp"], r["b_mhp"], r["b_planks"], r["b_canplank"]]
            t.check("B1 planks of condition 10 by level", want == got and close(r["b_light"], b.light, 1e-6) and r["b_vis"] == b.blocks_sight, f"lvl {r['lvl']} k {r['k']}: model {want} {b.light} {b.blocks_sight} oracle {got} {r['b_light']} {r['b_vis']}")
        elif k == "bar_cond_seq":
            seq = [int(x) for x in r["seq"].split(",")]
            b = D.Barricade()
            for c in seq[: r["k"]]:
                b.add_plank(c, 0)
            t.check("B1 mixed plank conditions (average)", [b.hp, b.planks, b.max_hp] == [r["b_hp"], r["b_planks"], r["b_mhp"]], f"{r['seq']} k {r['k']}: model {[b.hp, b.planks]} oracle {[r['b_hp'], r['b_planks']]}")
        elif k in ("bar_metal", "bar_bars"):
            b = D.Barricade()
            (b.add_metal if k == "bar_metal" else b.add_bars)(r["carp"], r["weld"])
            t.check("B2 metal sheet and bars by skill", [b.hp, b.max_hp, b.metal, b.bars] == [r["b_hp"], r["b_mhp"], r["b_metal"], r["b_bars"]], f"{k} {r['carp']}/{r['weld']}: model {[b.hp, b.max_hp, b.metal, b.bars]} oracle {[r['b_hp'], r['b_mhp'], r['b_metal'], r['b_bars']]}")


def probe_sprites(t, tl):
    """D2 and W2: health and flags of every door and window sprite (probe dc_s3)."""
    for r in rows("dc_s3"):
        k = r.get("kind")
        if k == "door_sprite" and r["ok"]:
            p = tl[r["sprite"]]
            want = D.door_health(p["props"], p["flags"] or [])
            t.check("D2 door health by sprite", r["hp"] == want and r["mhp"] == want, f"{r['sprite']}: model {want} oracle {r['hp']}/{r['mhp']}")
            t.check("D2 garage flag from tile data", r["garage"] == ("GarageDoor" in p["props"]), f"{r['sprite']}")
        elif k == "win_sprite" and r["ok"]:
            t.check("W2 window health 50", r["hp"] == D.WINDOW_HEALTH and r["invinc"] is False, f"{r['sprite']}: {r['hp']}")


def probe_windows(t):
    """W1: edge readings of a window in each state (probe dc_s3, win_state)."""
    for r in rows("dc_s3"):
        if r.get("kind") != "win_state":
            continue
        tag = r["tag"]
        state = {"toggled_open": "open", "toggled_closed": "closed", "setSmashed": "smashed", "smashWindow_true": "smashed", "smashWindow_false": "smashed", "glass_removed": "smashed_glass_removed",
                 "open_with_plank": "open_planks1", "addSheet": "closed"}.get(tag, tag)
        bar = None
        if tag.startswith("barricade") or tag == "open_with_plank":
            bar = D.Barricade()
            if tag == "barricade_1plank" or tag == "open_with_plank":
                bar.add_plank(10, 0)
            elif tag == "barricade_4planks":
                for _ in range(4):
                    bar.add_plank(10, 0)
            elif tag == "barricade_metal":
                bar.add_metal(0, 0)
        if tag in ("locked", "permalocked"):
            state = "closed"
        e = {k: v for k, v in D.window_edge(state, bar).items() if k != "sight_ignoring_doors"}
        got = {"blocked": r["e_ab"], "reach": r["e_reach_ab"], "sight": r["e_los_ab"], "climb": r["o_climb"]}
        sym = r["e_ab"] == r["e_ba"] and r["e_reach_ab"] == r["e_reach_ba"] and r["e_los_ab"] == r["e_los_ba"]
        t.check("W1 window edge by state (probe)", e == got and sym, f"{tag} {'N' if r['north'] else 'W'}: model {e} oracle {got} symmetric {sym}")


def probe_locks(t):
    """D3 and W3: a fresh door or window is locked at random (proportions, 5 sigma bracket)."""
    n = lk = key = 0
    for r in rows("dc_s3"):
        if r.get("kind") == "initial_locks_sprite":
            n += r["n"]; lk += r["locked"]; key += r["lbk"]
        elif r.get("kind") == "initial_locks":
            n += r["n"]; lk += r["after"]; key += r["lbk"]
    if n:
        for name, count, lo, hi in (("locked", lk, D.LOCK_CHANCE_LOW, D.LOCK_CHANCE_HIGH), ("locked by key", key, D.KEY_LOCK_CHANCE_LOW, D.KEY_LOCK_CHANCE_HIGH)):
            p = count / n
            sigma = math.sqrt(p * (1 - p) / n)
            t.check("D3 fresh door lock proportions", lo <= p - 5 * sigma and p + 5 * sigma <= hi, f"{name}: {count}/{n} = {p:.4f} +- {5 * sigma:.4f} outside [{lo}, {hi}]")


def parse_seq(text):
    return [int(x) for x in text[1:].split("_")]


def case_barricades(t, res):
    for cid, r in sorted(res.items()):
        if not cid.startswith("dc.bar."):
            continue
        parts = cid.split(".")
        kind = parts[2]
        b = D.Barricade()
        if kind == "plank":
            lvl, seq = int(parts[3][1:]), parse_seq(parts[4])
            for c in seq:
                b.add_plank(c, lvl)
            want = b.reads() + [b.present]
            rule = "B1 planks (cases: 11 levels x 9 sequences)"
        elif kind in ("metal", "bars"):
            carp, weld = int(parts[3][1:]), int(parts[4][1:])
            (b.add_metal if kind == "metal" else b.add_bars)(carp, weld)
            want = b.reads()
            rule = "B2 metal sheet and bars (cases)"
        elif kind == "mix":
            for what in parts[3:5]:
                if what == "plank":
                    b.add_plank(10, 0)
                elif what == "metal":
                    b.add_metal(0, 0)
                else:
                    b.add_bars(0, 0)
            want = b.reads()
            rule = "B3 mixing kinds (cases)"
        else:
            have, removed = int(parts[3][1:]), int(parts[4][1:])
            for _ in range(have):
                b.add_plank(10, 0)
            for _ in range(removed):
                b.remove_plank()
            want = [b.planks, b.hp, b.present, b.light]
            rule = "B4 removing planks (cases)"
        got = r["reads"] if r["ok"] else None
        t.check(rule, got is not None and len(got) == len(want) and all((close(w, g, 1e-6) if isinstance(w, float) else w == g) for w, g in zip(want, got)), f"{cid}: model {want} oracle {got or r.get('error')}")


DOOR_CONFIG = {"closed": (False, 0), "locked": (False, 0), "lockedbykey": (False, 0), "open": (True, 0), "metal": (False, "metal"), "bars": (False, "bars")}


def config_barricade(state):
    b = D.Barricade()
    if state.startswith("planks") or state.startswith("open_planks"):
        for _ in range(int(state[-1])):
            b.add_plank(10, 0)
    elif state == "metal":
        b.add_metal(0, 0)
    elif state == "bars":
        b.add_bars(0, 0)
    return b if b.present or state == "empty_barricade" else None


def case_edges(t, res):
    for cid, r in sorted(res.items()):
        if not cid.startswith("dc.edge."):
            continue
        _, _, kind, side, state = cid.split(".", 4)
        bar = config_barricade(state)
        if kind == "door":
            is_open = state in ("open", "open_planks4")
            e = D.door_edge(is_open, bar)
            want = [e["blocked"], e["blocked"], e["reach"], e["reach"], e["sight"], e["sight"], e["sight_ignoring_doors"], is_open, bar is not None]
            rule = "D1 door edge by state (cases)"
        else:
            e = D.window_edge("closed" if state in ("locked", "permalocked", "empty_barricade") or state.startswith("planks") or state in ("metal", "bars") else state, bar)
            is_open = state in ("open", "open_planks1")
            smashed = state.startswith("smashed")
            want = [e["blocked"], e["blocked"], e["reach"], e["reach"], e["sight"], e["sight"], e["sight_ignoring_doors"], is_open, bar is not None, smashed, e["climb"], D.WINDOW_HEALTH]
            rule = "W1 window edge by state (cases)"
        got = r["reads"] if r["ok"] else None
        t.check(rule, got == want, f"{cid}: model {want} oracle {got or r.get('error')}")


def case_sprites(t, res, tl):
    for cid, r in sorted(res.items()):
        if cid.startswith("dc.doorsprite."):
            p = tl[cid[len("dc.doorsprite."):]]
            props, flags = p["props"], p["flags"] or []
            h = D.door_health(props, flags)
            want = [h, h, "GarageDoor" in props, D.barricade_allowed(props), "forceLocked" in props or "forceLocked" in flags]
            t.check("D2 door sprites (cases)", r["ok"] and r["reads"] == want, f"{cid}: model {want} oracle {r.get('reads')}")
        elif cid.startswith("dc.winsprite."):
            want = [D.WINDOW_HEALTH, True, False]
            t.check("W2 window sprites (cases)", r["ok"] and r["reads"] == want, f"{cid}: model {want} oracle {r.get('reads')}")


def case_containers(t, res, tl):
    for cid, r in sorted(res.items()):
        if not cid.startswith("dc.container."):
            continue
        props = tl[cid[len("dc.container."):]]["props"]
        if M.container_count(props) == 0:
            t.check("C1 sprites that make no container (cases)", not r["ok"], f"{cid}: expected an error, got {r.get('reads')}")
            continue
        c = M.container(props)
        want = [M.container_count(props), c["type"], c["cap"], c["fridge"], c["freezer"], c["reduction"], c["put"], c["take"], c["open"], c["close"]]
        got = r["reads"] if r["ok"] else None
        t.check("C1 container from sprite: type, capacity, sounds (cases)", got is not None and [None if x is None else x for x in got] == want, f"{cid}: model {want} oracle {got or r.get('error')}")


def probe_containers(t, tl):
    for r in rows("dc_s5"):
        k = r.get("kind")
        if k == "csprite" and r.get("count") == 2:
            f = M.freezer(tl[r["sprite"]]["props"])
            t.check("C3 freezer compartment of a fridge", [r["type2"], r["cap2"], r["freezer2"], r["fridge2"], r.get("fpos2")] == [f["type"], f["cap"], f["freezer"], f["fridge"], f["position"]], f"{r['sprite']}: model {f} oracle {[r['type2'], r['cap2'], r['freezer2'], r.get('fpos2')]}")
        elif k == "mapcont":
            props = tl.get(r["sprite"], {}).get("props", {})
            c = M.container(props) if props.get("container") else None
            t.check("C2 containers of the loaded map equal the sprite's", c is not None and r["type"] == c["type"] and r["cap"] == c["cap"], f"{r['sprite']}: model {c} oracle {r['type']} {r['cap']}")
        elif k == "mv_item":
            props = tl[r["sprite"]]["props"]
            w = M.moveable_weight(props)
            named = r["name"] != "Base.Moveable"
            t.check("M1 moveable item weight from PickUpWeight", close(r["weight2"], w, 1e-5) and close(r["weight"], w if named else 0, 1e-5), f"{r['sprite']}: model {w} (named {named}) oracle {r['weight']} {r['weight2']}")


def probe_keys_curtains(t):
    """D4: a key with the door's number (loose or on a ring) unlocks and opens, nothing else does. W5: a sheet curtain starts open; closed it stops sight, never walking."""
    for r in rows("dc_s5"):
        k = r.get("kind")
        if k == "key_try":
            tag = r["tag"]
            opens = "key_match" in tag or "ring_match" in tag or "_key_far" in tag
            want = [opens, not opens]
            t.check("D4 keys: only a matching key opens a locked door", [r["after"], r["locked_after"]] == want and r["before"] is False, f"{tag}: model {want} oracle {[r['after'], r['locked_after']]}")
        elif k == "mapdoor_try":
            t.check("D4 map doors without a key stay shut (44 tries)", r["after"] is False and r["before"] is False, f"{r['x']},{r['y']} {r['side']} {r['lock']}")
        elif k == "curtain":
            blocked = r["before_ab"]
            ok = (r["has"] and r["cur_open"] is True and r["after_los_ab"] == "ClearThroughWindow" and r["after_ab"] == blocked and r["cur_open2"] is False
                  and r["toggled_los_ab"] == "Blocked" and r["toggled_los_ba"] == "Blocked" and r["toggled_ab"] == blocked and r["cur_open3"] is True and r["back_los_ab"] == "ClearThroughWindow")
            t.check("W5 sheet curtain: open at first, closed stops sight, not walking", ok, f"north {r['north']} window open {r['winopen']}: {r}")
        elif k == "window_locks":
            p = r["locked"] / r["n"]
            sigma = math.sqrt(p * (1 - p) / r["n"])
            t.check("W3 fresh window lock proportion (once on a square)", D.WINDOW_LOCK_CHANCE_LOW <= p - 5 * sigma and p + 5 * sigma <= D.WINDOW_LOCK_CHANCE_HIGH, f"locked {r['locked']}/{r['n']}")
            t.check("W3 a window added to a square is not permanently locked", r["perma"] == 0 and r["hp50"] == r["n"], f"perma {r['perma']} hp50 {r['hp50']} of {r['n']}")
        elif k == "multi" and r["tag"].endswith("toggle_first"):
            first_open = r["open1"] is True
            others_shut = all(r.get(f"open{i}") in (False, None) for i in (2, 3))
            t.check("D6 one leaf opens per toggle: the others stay shut", first_open and others_shut, f"{r['tag']}: {r}")
        elif k == "multi" and r["tag"].endswith("toggle_second"):
            t.check("D6 a second toggle straight after has no effect (open: sim.doors.multi.002)", r["open2"] is False, f"{r['tag']}: {r}")
        elif k == "dmg_door":
            t.check("D7 direct damage does nothing to a door (health 500, 6 calls)", r["hp"] == D.DOOR_HEALTH and r["objs"] == "IsoObject|Door", f"k {r['k']}: {r['hp']}")
        elif k == "dmg_window":
            want = max(0, D.WINDOW_HEALTH - 20 * r["k"])
            t.check("W4 direct damage of 20 breaks a window at health 0", r["hp"] == want and r["smashed"] == (want == 0), f"k {r['k']}: model {want} oracle {r['hp']} smashed {r['smashed']}")


def probe_door_states(t):
    """D1 from the first probe run dc_d1: a door in five states, north and west edges."""
    for r in rows("dc_d1"):
        if r.get("kind") != "door_state":
            continue
        is_open = r["tag"] == "open"
        e = D.door_edge(is_open)
        got = {"blocked": r["e_ab"], "reach": r["e_reach_ab"], "sight": r["e_los_ab"], "sight_ignoring_doors": r["e_los_ab_ign"]}
        sym = r["e_ab"] == r["e_ba"] and r["e_reach_ab"] == r["e_reach_ba"] and r["e_los_ab"] == r["e_los_ba"]
        t.check("D1 door edge by state (probe)", e == got and sym and r["o_open"] == is_open, f"{r['tag']} {'N' if r['north'] else 'W'}: model {e} oracle {got}")
        if r["tag"] in ("locked", "lockedbykey"):
            t.check("D3 locked by key implies locked (probe)", r["o_locked"] is True and (r["o_lbk"] is (r["tag"] == "lockedbykey")), f"{r['tag']}: {r['o_locked']} {r['o_lbk']}")


def probe_hits(t):
    """D7: weapon hits on doors, windows and barricades (runs dc_d8, dc_d6 inside dc_s5)."""
    hits = big = 0
    for r in rows("dc_d8"):
        k = r.get("kind")
        if k == "door_hits":
            d = r["doordmg"]
            for seq in r["seqs"].split(";"):
                for v in (int(x) for x in seq.split(",") if x):
                    hits += 1
                    big += v == D.CRITICAL_FACTOR * d
                    t.check("D7 a door hit does the weapon's damage or four times it", v in (d, D.CRITICAL_FACTOR * d), f"{r['weapon']} damage {d}: hit {v}")
        elif k == "window_hits":
            t.check("D7 any weapon hit smashes a window at once", all(seq == "50s" for seq in r["seqs"].split(";")), f"{r['weapon']}: {r['seqs']}")
        elif k == "barricade_hits":
            door_damage = {"Base.Axe": 35, "Base.BaseballBat": 5, "Base.Hammer": 9, "Base.Sledgehammer": 40}[r["weapon"]]
            got = [tuple(int(x) for x in item.split("/")) for item in r["seq"].split()]
            want = D.barricade_hits(door_damage, hits=len(got))
            t.check("D7 barricade hit by a weapon: planks fall one at a time", got == want and r["door_hp"] == D.DOOR_HEALTH, f"{r['weapon']}: first differing {[(a, b) for a, b in zip(got, want) if a != b][:2]}")
        elif k == "barricade_damage":
            got = [tuple(int(x) for x in item.split(":")[1].split("/")) for item in r["seq"].split()]
            want = D.barricade_hits(20, hits=8)      # a direct damage of 100 equals a weapon of door damage 20 on a barricade
            t.check("D7 direct damage of 100 takes 100 from a plank", got == want, f"{got} against {want}")
    if hits:
        p = big / hits
        sigma = math.sqrt(p * (1 - p) / hits)
        t.check("D7 the big hit chance", D.CRITICAL_CHANCE_LOW <= p - 5 * sigma and p + 5 * sigma <= D.CRITICAL_CHANCE_HIGH, f"{big}/{hits} = {p:.4f}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--show", type=int, default=5)
    a = ap.parse_args()
    t = Tally(a.show)
    tl = tiles()
    probe_barricades(t)
    probe_sprites(t, tl)
    probe_windows(t)
    probe_locks(t)
    name, res = simcheck.load_results("dc_cases")
    for line in (ROOT / "tests/sim/cases/doors_containers/all.jsonl").read_text().splitlines():
        cid = json.loads(line)["id"]
        t.check("validity: every case answered once (7 sprites make no container: an error is the answer)", cid in res and (res[cid]["ok"] or cid.startswith("dc.container.")), cid)
    case_barricades(t, res)
    case_edges(t, res)
    case_sprites(t, res, tl)
    case_containers(t, res, tl)
    probe_containers(t, tl)
    probe_keys_curtains(t)
    probe_door_states(t)
    probe_hits(t)
    return 1 if t.report() else 0


if __name__ == "__main__":
    sys.exit(main())
