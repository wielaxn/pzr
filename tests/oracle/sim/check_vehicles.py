#!/usr/bin/env python3
"""Checks spec/sim/vehicles.md against the oracle: model_vehicles.py against the golden runs of tests/oracle/vehicles/probes (stock server, class B).
Each rule prints how many cases agree. Runs are the newest valid golden run of each id under .local/golden/sim/ (never committed).
  tests/oracle/vehicles/run.sh PROBE RUNID [port] [--data pzr_veh_list.txt=tests/sim/cases/vehicles/vehicle_all.tsv ...]
  python3 tests/oracle/sim/check_vehicles.py [--show N]
Run ids: veh_v10 (spawn survey, all 221 vehicles with parts x 6), veh_v12 (zombie hits, first damage sweeps), veh_v21 (damage from a clean state),
veh_v17b (locks), veh_v25 (uninstalled doors, start cases, containers), veh_v18/v20/v24 (engine start sweeps), veh_v19/v22 (time passing),
veh_v23 (zombie damage by vehicle, odd inputs)."""
import argparse, csv, glob, json, math, re, sys
from collections import Counter, defaultdict
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))
import regen_tables  # noqa: E402  (makes the generated case files that are not committed)
import model_vehicles as M

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "sim"


def lines(run_id):
    runs = sorted(glob.glob(str(GOLDEN / run_id / "2026*")))
    if not runs:
        return None
    return [json.loads(l) for l in (Path(runs[-1]) / "out.jsonl").read_text().splitlines()]


class Tally:
    def __init__(self, show):
        self.ok, self.bad, self.why, self.show = Counter(), Counter(), defaultdict(list), show

    def check(self, rule, cond, what=""):
        if cond:
            self.ok[rule] += 1
        else:
            self.bad[rule] += 1
            self.why[rule].append(what)

    def report(self, title):
        print(title)
        for rule in sorted(set(self.ok) | set(self.bad)):
            n = self.ok[rule] + self.bad[rule]
            print(f"  {rule}: {self.ok[rule]} of {n} agree")
            for w in self.why[rule][: self.show]:
                print(f"       {w}")
        return sum(self.bad.values())


def script_values():
    regen_tables.require(ROOT / "tests/sim/cases/vehicles/vehicle_all.tsv", ROOT)
    with open(ROOT / "tests/sim/cases/vehicles/vehicle_all.tsv") as f:
        return {r["name"]: r for r in csv.DictReader(f, delimiter="\t")}


# ---- A. spawn survey ---------------------------------------------------------------------------------------------------------------------
TRAILERS = {"Trailer", "TrailerAdvert", "TrailerCover", "Trailer_Horsebox", "Trailer_Livestock"}
ALIASED_FALLBACK = {"CarLightsPolice", "PickUpVanBuilder", "PickUpVanLightsCarpenter", "PickUpVanLightsPolice", "PickUpVanMetalworker", "RaceCarBurnt", "StepVan_Mechanic",
                    "VanBuilder", "VanCarpenter", "VanGardener", "VanMechanic", "VanMetalworker", "VanSeats_Mural"}


def aliased_names():
    """Names whose spawn gave another vehicle in the name survey (run veh_v28); the fixed list is what that run showed."""
    L = lines("veh_v28")
    if not L:
        return set(ALIASED_FALLBACK)
    return {d["asked"] for d in L if d.get("kind") == "name" and d["asked"] != d["got"].split(".")[-1]}
NO_ITEM_PARTS = {"Engine", "Heater", "PassengerCompartment"}


def script_texts():
    """Definition text of each vehicle script from the scripts dump (class B of the install's script files)."""
    runs = sorted(glob.glob(str(ROOT / ".local/golden/scripts_dump/2026*")))
    out = {}
    if runs:
        for line in open(Path(runs[-1]) / "snapshots.jsonl"):
            d = json.loads(line)
            if d.get("kind") == "vehicle":
                out[d["name"]] = " ".join(b if isinstance(b, str) else json.dumps(b) for b in d["bodies"])
    return out


def check_spawn(t):
    L = lines("veh_v10")
    if L is None:
        print("no veh_v10 run"); return
    sv = script_values()
    alias = aliased_names()
    spawns = [d for d in L if d.get("kind") == "spawn"]
    parts = defaultdict(list)
    for d in L:
        if d.get("kind") == "part":
            parts[d["name"]].append(d)
    fails = [d for d in L if d.get("kind") == "fail"]
    names = set(sv)
    t.check("S1 every vehicle with parts spawns on every try (1326 spawns, 0 failures)", len(fails) == 0 and len(spawns) == 6 * len(names), f"{len(fails)} failures, {len(spawns)} spawns")
    for d in spawns:
        s = sv[d["name"]]
        t.check("S3 the engine is idle and off, not hot-wired, no alarm, no rust at spawn", d["state"] == "Idle" and not d["hot"] and not d["alarmed"] and d["rust"] == 0 and d["op"], d["name"])
        t.check("S7 engine quality is 95 to 100 (0 for a trailer, which has no engine)", (95 <= d["eq"] <= 100) or (d["eq"] == 0 and d["pow"] == 0), f"{d['name']} {d['eq']}")
        has_battery = any(p["id"] == "Battery" for p in parts[d["name"]])
        t.check("S9 battery charge at spawn is above 0.8 and at most 1 (0 when the vehicle has no battery part)", (0.8 < d["bat"] <= 1.0) if has_battery else d["bat"] == 0, f"{d['name']} {d['bat']}")
        if d["name"] in TRAILERS:
            t.check("S5b a trailer has engine power 0 although its script names an engine force", d["pow"] == 0, d["name"])
        elif d["name"] not in alias:
            t.check("S5 engine power equals the script's engine force (not for trailers and the 13 names that spawn another vehicle)", d["pow"] == float(s["EngineForce"]), f"{d['name']} {d['pow']} {s['EngineForce']}")
        t.check("S12 the passenger count of the spawn equals the number of passenger positions in the script", d["seats"] == int(float(s["PassengerCount"])), d["name"])
        t.check("S4 the part count of the spawn equals the script's part count (not for the 13 names that spawn another vehicle)", d["parts"] == int(float(s["PartCount"])) or d["name"] in alias, d["name"])
    texts = script_texts()
    for d in spawns:
        m = re.findall(r"\bmaxSpeed\s*=\s*([-0-9.]+)", texts.get(d["name"], ""))
        if m and d["name"] not in alias:
            t.check("S6 maximum speed equals the number the vehicle's own script text gives (the others take it from a template)", float(m[-1]) == d["maxs"], f"{d['name']} {d['maxs']} {m[-1]}")
    for name, ps in parts.items():
        s0 = [d for d in spawns if d["name"] == name and d["rep"] == 1][0]
        w = sum(p["iweight"] for p in ps if p["iweight"] > 0)
        c = sum(p["contweight"] for p in ps if p["contweight"] > 0)
        t.check("M1 mass = script mass + weights of installed items + weights of container contents, rounded to the nearest whole number", abs(s0["mass"] - (s0["init"] + w + c)) <= 0.5 + 1e-3, f"{name} {s0['mass']} {s0['init']} {w} {c}")
        for p in ps:
            t.check("S11 the engine, heater and passenger compartment parts never hold an item", (p["id"] not in NO_ITEM_PARTS) or p["item"] == "", f"{name} {p['id']}")
            t.check("S11b a part's condition is 100 or between 65 and 99 (part condition at spawn)", p["cond"] == 100 or 65 <= p["cond"] <= 99, f"{name} {p['id']} {p['cond']}")


def check_names(t):
    L = lines("veh_v28")
    if not L:
        print("no veh_v28"); return
    sv = script_values()
    N = [d for d in L if d.get("kind") == "name"]
    asked = {d["asked"] for d in N}
    t.check("S4n every one of the 241 vehicle scripts can be spawned by name (3 tries each, no failure)", len(asked) == 241 and not [d for d in L if d.get("kind") == "name_fail"], f"{len(asked)} names")
    alias = defaultdict(set)
    for d in N:
        if d["asked"] != d["got"].split(".")[-1]:
            alias[d["asked"]].add(d["got"])
    t.check("S4n2 exactly 13 of the 241 names give another vehicle in some spawns", len(alias) == 13, f"{len(alias)}: {sorted(alias)}")
    for d in N:
        if d["asked"] not in alias:
            t.check("S4n3 a name that is not one of the 13 always gives its own script (init mass equals the script's mass)", d["init"] == float(sv.get(d["asked"], {"Mass": d["init"]})["Mass"]), d["asked"])
    t.check("E6n the key is already in the ignition in a few percent of fresh spawns (1 to 3 percent)", 0.005 <= sum(1 for d in N if d["keys"]) / len(N) <= 0.03, f"{sum(1 for d in N if d['keys'])} of {len(N)}")


def check_alias(t):
    L = lines("veh_v29")
    if not L:
        print("no veh_v29"); return
    for d in L:
        if d.get("kind") != "alias":
            continue
        got = {k.split(".")[-1]: v for k, v in d["got"].items()}
        if d["asked"] in M.ALIAS_TABLE:
            top, allowed = M.ALIAS_TABLE[d["asked"]]
            t.check("S4a every vehicle a type name gave is in the table of the spec", set(got) <= allowed, f"{d['asked']} {got}")
            t.check("S4b the vehicle the table names first is the one given most often", max(got, key=got.get) == top, f"{d['asked']} {got}")
        else:
            t.check("S4c an ordinary name gives its own script in 60 of 60 spawns", got == {d["asked"]: 60}, f"{d['asked']} {got}")
    A = [d for d in L if d.get("kind") == "alias1"]
    lo, hi = M.KEY_IN_IGNITION_RATE
    t.check("E6k a few percent of fresh spawns have the key in the ignition", lo <= sum(1 for d in A if d["keys"]) / len(A) <= hi, f"{sum(1 for d in A if d['keys'])} of {len(A)}")


# ---- B. zombie hits ------------------------------------------------------------------------------------------------------------------------
def check_zombie_hits(t):
    for run in ("veh_v12", "veh_v23"):
        L = lines(run)
        if L is None:
            print("no", run); continue
        for d in L:
            if d.get("kind") not in ("zhit", "zhit_veh", "zhit_mass") or d.get("ret") is None:
                continue
            exp = M.zombie_hit_damage(d["speed"])
            t.check(f"H1 the hit returns (speed - 2) squared over 32.4 for speed above 2, else 0 ({run})", abs(d["ret"] - exp) < 1e-4 * max(1, exp), f"speed {d['speed']} got {d['ret']} want {exp}")
            if d.get("kind") == "zhit":
                after = M.zombie_health_after(d["h0"], d["speed"])
                t.check(f"H2 health after the hit = health minus the damage, at least 0 ({run})", abs(d["h1"] - after) < 1e-4, f"{d['speed']} h0 {d['h0']} h1 {d['h1']} want {after}")
                t.check(f"H3 the zombie is dead exactly when the damage reaches its health ({run})", d["dead"] == (exp >= d["h0"]), f"{d['speed']} h0 {d['h0']} dead {d['dead']}")
        for d in L:
            if d.get("kind") == "zhealth":
                t.check("H3z a script-made zombie starts with health between 1.8 and 2.1", 1.79 < d["min"] and d["max"] < 2.11, str(d))


# ---- C. damage calls ------------------------------------------------------------------------------------------------------------------------
def check_damage(t):
    L = lines("veh_v21")
    if L is None:
        print("no veh_v21"); return
    for d in L:
        if d.get("kind") != "dmg":
            continue
        x, call, dd = d["x"], d["call"], (d["d"] if isinstance(d["d"], dict) else {})
        v = d["veh"]
        if call == "front":
            lo, hi = M.front_hit_bounds(x)
            if x >= 5:
                t.check("D1 front hit by a character (x of 5 or more): the engine door always drops, by x-10 to x+2", "EngineDoor" in dd and lo <= dd["EngineDoor"] <= hi, f"{v} x={x} {dd.get('EngineDoor')} {lo}-{hi}")
            else:
                t.check("D1b front hit by a character (x below 5): when the engine door drops it is by x-10 to x+2 (at least 1)", "EngineDoor" not in dd or lo <= dd["EngineDoor"] <= hi, f"{v} x={x} {dd.get('EngineDoor')}")
            for p in ("HeadlightLeft", "HeadlightRight"):
                t.check("D1h each front headlight drops 1 to 3 when hit by that call", p not in dd or 1 <= dd[p] <= 3, f"{p} {dd.get(p)}")
        if call == "rear":
            lo, hi = M.front_hit_bounds(x)
            if x >= 5:
                t.check("D2 rear hit by a character (x of 5 or more): the trunk bed always drops, by x-10 to x+2", "TruckBed" in dd and lo <= dd["TruckBed"] <= hi, f"{v} x={x} {dd.get('TruckBed')} {lo}-{hi}")
            else:
                t.check("D2b rear hit by a character (x below 5): when the trunk bed drops it is by x-10 to x+2 (at least 1)", "TruckBed" not in dd or lo <= dd["TruckBed"] <= hi, f"{v} x={x} {dd.get('TruckBed')}")
        if call in ("crash_front", "damage"):
            lo, hi = M.crash_front_door_bounds(x)
            t.check("D3 front crash: engine door drops within the envelope 0.76x-6 to 0.78x+4", "EngineDoor" in dd and lo <= dd["EngineDoor"] <= hi, f"{v} {call} x={x} {dd.get('EngineDoor')} {lo}-{hi}")
            for p in ("HeadlightLeft", "HeadlightRight"):
                if p in dd:
                    t.check("D3h front crash: a headlight that is hit drops by floor(x/1.3)", dd[p] == M.crash_front_headlight_drop(x), f"{v} x={x} {dd[p]} want {M.crash_front_headlight_drop(x)}")
        if call == "crash_rear":
            lo, hi = M.crash_rear_trunk_bounds(x)
            t.check("D4 rear crash: trunk bed drops within 0.6x-6 to 0.6x+3", "TruckBed" in dd and lo <= dd["TruckBed"] <= hi, f"{v} x={x} {dd.get('TruckBed')} {lo}-{hi}")
            for p in ("HeadlightRearLeft", "HeadlightRearRight"):
                if p in dd:
                    t.check("D4h rear crash: a rear headlight that is hit drops by floor(0.59x)", dd[p] == M.crash_rear_headlight_drop(x), f"{v} x={x} {dd[p]} want {M.crash_rear_headlight_drop(x)}")
        t.check("D5 a damage call never raises a part's condition and never lowers it below 0", all(0 < k <= 100 for k in dd.values()), str(dd))


# ---- D. locks ------------------------------------------------------------------------------------------------------------------------------
def check_locks(t):
    L = lines("veh_v17b")
    if L is None:
        print("no veh_v17b"); return
    for d in L:
        if d.get("kind") != "lock":
            continue
        own = d["key"] in ("own", "own_ring")
        exp = M.lock_rules(d["door"], d["locked"], own, d["window"], d["installed"])
        got = (d["canOpen"], d["canLock"], d["canUnlock"])
        t.check("L1/L2 can-open, can-lock and can-unlock follow the key, the window and the door kind", exp == got, f"{d['door']} locked={d['locked']} key={d['key']} win={d['window']} got {got} want {exp}")
        t.check("L3 flipping the lock works exactly when the matching can-answer is yes", M.lock_after_toggle(d["door"], d["locked"], own, d["window"], d["installed"]) == d["afterToggle"], f"{d['door']} {d['key']} {d['window']}")
    L = lines("veh_v25")
    if L is not None:
        for d in L:
            if d.get("kind") == "door_inst":
                exp = M.lock_rules(d["id"], d["locked"], True, "intact", d["installed"])
                t.check("L4 a door whose part is not installed answers exactly as an installed one", exp == (d["canOpen"], d["canLock"], d["canUnlock"]), str(d))


# ---- E. engine starts ------------------------------------------------------------------------------------------------------------------------
def starts():
    rows = []
    for run in ("veh_v18", "veh_v20", "veh_v24", "veh_v30"):
        L = lines(run)
        if L:
            rows += [dict(d, run=run) for d in L if d.get("kind") == "start" and "cond" in d]
    return rows


def started(d):
    return "StartingSuccess" in d["seq"]


def failed(d):
    return "StartingFailed" in d["seq"]


def check_starts(t):
    rows = starts()
    if not rows:
        print("no start runs"); return
    low = []
    for d in rows:
        seq = d["seq"].split(",")
        retried = "RetryingStarting" in d["seq"]
        t.check("E1 an attempt without a retry settles 15 to 18 updates after the call: Running (or an engine that stalls at once) after a success, Idle after a failure", retried or any(s.split("@")[0] in ("Running", "Idle", "ShuttingDown") and 15 <= int(s.split("@")[1]) <= 18 for s in seq), f"{d['cond']} {d['eq']} {d['bat']} {d['seq']}")
        t.check("E1b an attempt that retries goes through RetryingStarting and Starting, retries up to 5 times (about 21 updates apart) and, when polled for 100 updates, settles in that time unless the next retry is still running", (not retried) or ("Starting@" in d["seq"] and d["seq"].count("RetryingStarting") <= 5 and (d["run"] != "veh_v20" or any(s.split("@")[0] in ("Running", "Idle", "ShuttingDown") for s in seq) or seq[-1].split("@")[0] in ("RetryingStarting", "Starting"))), d["seq"])
        if d["cond"] == 0:
            t.check("E2 an engine at condition 0 never starts and the battery is not used", failed(d) and not started(d) and abs(d["bat1"] - d["bat0"]) < 1e-3, str(d))
        elif d["bat"] <= M.MAX_CHARGE_NEVER_STARTS:
            t.check("E3 a battery at 0.125 or less never starts the engine; the attempt still costs 0.025", failed(d) and abs((d["bat0"] - d["bat1"]) - M.BATTERY_PER_START) < 1e-3, f"{d['bat']} {d['seq']} {d['bat0'] - d['bat1']}")
        elif d["bat"] >= M.MIN_CHARGE_ALWAYS_STARTS and d["eq"] == 100 and d["cond"] > 0:
            t.check("E4 a battery at 0.13 or more with engine quality 100 always starts the engine", started(d), f"{d['cond']} {d['bat']} {d['seq']}")
            t.check("E5 an attempt uses 0.025 of charge; a running engine gives back a little during the poll", 0.021 < d["bat0"] - d["bat1"] <= 0.0255, f"{d['bat0'] - d['bat1']}")
        if d["eq"] == 100 and d["bat"] >= 0.3 and d["cond"] >= 60:
            t.check("E8a with condition 60 or more the engine does not stall in the first 100 updates", "ShuttingDown" not in d["seq"], d["seq"])
        if d["eq"] == 100 and d["bat"] >= 0.3 and 0 < d["cond"] <= 5:
            low.append((started(d), "ShuttingDown" in d["seq"]))
    t.check("E8b with condition 5 or less a started engine stalls within 100 updates at least 90 percent of the time", sum(1 for st, sh in low if st and sh) >= 0.9 * max(1, sum(1 for st, _ in low if st)), f"{sum(1 for st, sh in low if st and sh)} of {sum(1 for st, _ in low if st)}")
    # quality: certain cases and the measured rates
    for q, lo, hi in ((100, 1.0, 1.0), (1, 0.0, 0.0)):
        ds = [d for d in rows if d["eq"] == q and d["cond"] >= 70 and d["bat"] >= 0.3]
        if ds:
            rate = sum(map(started, ds)) / len(ds)
            t.check("E7a engine quality 100 always starts it and quality 1 never does", lo <= rate <= hi, f"quality {q}: {rate}")
    for d in rows:
        if d["bat"] >= M.MIN_CHARGE_ALWAYS_STARTS and d["cond"] >= 70 and d["eq"] == 100:
            pass
    rates = {}
    for lo, hi, p in M.START_RATE_BRACKETS:
        ds = [d for d in rows if lo <= d["eq"] <= hi and d["cond"] >= 70 and d["bat"] >= 0.3 and d["eq"] != 100 or (lo == 100 and d["eq"] == 100 and d["cond"] >= 70 and d["bat"] >= 0.3)]
        if ds:
            n, k = len(ds), sum(map(started, ds))
            sd = math.sqrt(max(p * (1 - p), 0.0025) * n)
            t.check(f"E7 start rate in the quality bracket {lo}-{hi} is {p} within 4 standard deviations (fitted table, statistical)", abs(k - p * n) <= 4 * sd + 0.5, f"{k} of {n}")
    for q in sorted({d["eq"] for d in rows}):
        ds = [d for d in rows if d["eq"] == q and d["cond"] >= 70 and d["bat"] >= 0.3]
        if len(ds) >= 30:
            rates[q] = (sum(map(started, ds)), len(ds))
    return rates


# ---- F. time passing --------------------------------------------------------------------------------------------------------------------
def check_world(t):
    L = lines("veh_v19")
    if L:
        by = defaultdict(list)
        for d in L:
            if d.get("kind") == "w":
                by[d["tag"]].append(d)
        for tag, ds in by.items():
            first, last = ds[0], ds[-1]
            hours = last["age"] - first["age"]
            t.check("W0 world time passes (more than 8 game hours in the run)", hours > 8, f"{tag} {hours}")
            t.check("W1 nothing about the vehicle's parts changes over time (sum of part conditions, mass, position)", last["condsum"] == first["condsum"] and last["mass"] == first["mass"] and last["x"] == first["x"] and last["y"] == first["y"], tag)
            t.check("B3 fuel does not fall while the engine idles with nobody driving", last["gas"] == first["gas"], f"{tag} {first['gas']} {last['gas']}")
            if tag in ("parked", "lights_off_engine_off", "lights_on_engine_off", "running_empty_tank", "running_engine5", "running_bat0", "lights_on_bat_low"):
                t.check("B2 an engine that is off, or did not start, leaves the battery as it was, lights or not, with nobody in the car", abs(last["bat"] - first["bat"]) < 1e-6, f"{tag}")
            if tag in ("running", "running_lights"):
                rate = (last["bat"] - first["bat"]) / hours
                t.check("B1 a running engine charges the battery at 0.06 per game hour, lights or not (until full)", abs(rate - M.CHARGE_PER_GAME_HOUR) < 0.003, f"{tag} {rate}")
    L = lines("veh_v22")
    if L:
        by = defaultdict(list)
        for d in L:
            if d.get("kind") == "l":
                by[d["tag"]].append(d)
        for tag, ds in by.items():
            hours = ds[-1]["age"] - ds[0]["age"]
            rate = (ds[-1]["bat"] - ds[0]["bat"]) / hours
            want = {"driver_lights_on": -0.012, "driver_running_lights_off": 0.06, "driver_running_lights_on": 0.06}.get(tag, 0.0)
            t.check("B2d the battery changes per game hour by -0.012 (driver seated, lights on, engine off), +0.06 (engine running) or 0 (anything else)", abs(rate - want) < 0.002, f"{tag} {rate} want {want}")


# ---- G. containers and starts with parts missing ----------------------------------------------------------------------------------------
def check_misc(t):
    L = lines("veh_v25")
    if not L:
        return
    for d in L:
        if d.get("kind") == "startcase":
            seq = d["seq"]
            ok = "StartingSuccess" in seq
            want = {"good": True, "wrong_key": True, "empty_tank": False, "no_battery": False, "tank_removed": False, "hotwired_no_key": None}.get(d["tag"])
            if want is not None:
                t.check("E10 start with a key in the ignition (right or wrong) succeeds; with an empty tank, no battery or no tank it does not", ok == want, f"{d['tag']} {seq}")


def check_keys(t):
    for run in ("veh_v26", "veh_v27"):
        L = lines(run)
        if not L:
            continue
        for d in L:
            if d.get("kind") == "keycase":
                ok = "StartingSuccess" in d["seq"]
                want = d["flag"] or d["tag"] in ("current_key", "wrong_key_current", "hotwired", "hotwired_broken")
                t.check("E6a the default start works with any key in the ignition or a hot-wire; the allow-without-key flag starts with nothing", ok == want, f"{d['tag']} driver={d['driver']} flag={d['flag']} {d['seq']}")
                t.check("E5a every start attempt takes 0.025 of charge (key or not)", abs(d["dbat"] + 0.025) < 0.0012, f"{d['tag']} {d['dbat']}")
            if d.get("kind") == "startcase" and d["tag"].startswith("no_key"):
                t.check("E6c a fresh spawn without a key in the ignition does not start (all but the one case of veh_v25)", "StartingSuccess" not in d["seq"] or run == "veh_v25", f"{run} {d['tag']} {d['seq']}")


def check_hotwire(t):
    L = lines("veh_v32")
    if not L:
        print("no veh_v32"); return
    for d in L:
        if d.get("kind") != "hot":
            continue
        n = d["ok"] + d["broken"] + d["none"]
        for name, k, p in (("success", d["ok"], M.hotwire_success(d["level"])), ("jam", d["broken"], M.hotwire_jam(d["level"]))):
            sd = math.sqrt(max(p * (1 - p), 0.01) * n)
            t.check(f"E12 hot-wire {name} chance by skill number follows the fitted line within 4 standard deviations (300 attempts per number)", abs(k - p * n) <= 4 * sd + 1, f"level {d['level']} {name} {k} of {n}, want {p * n:.0f}")
        t.check("E12b an attempt ends hot-wired, jammed or unchanged, never both", d["ok"] + d["broken"] + d["none"] == 300, str(d))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--show", type=int, default=3)
    a = ap.parse_args()
    t = Tally(a.show)
    check_spawn(t); check_names(t); check_alias(t); check_zombie_hits(t); check_damage(t); check_locks(t); rates = check_starts(t); check_world(t); check_misc(t); check_keys(t); check_hotwire(t)
    bad = t.report("vehicle model against the oracle")
    if rates:
        print("engine start rate by quality (condition >= 70, charge >= 0.3), started / tried:")
        print("  " + "  ".join(f"q{q}: {s}/{n}" for q, (s, n) in sorted(rates.items(), reverse=True)))
    total = sum(t.ok.values()) + sum(t.bad.values())
    print(f"TOTAL {sum(t.ok.values())} of {total} agree, {bad} disagree")
    return 0


if __name__ == "__main__":
    sys.exit(main())
