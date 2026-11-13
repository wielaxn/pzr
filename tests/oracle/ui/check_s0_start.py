#!/usr/bin/env python3
"""Checks the start rules of spec/sim/live-start.md (LS rules) against the rows of the stock client's new solo game
(probes S0_start_hooks.lua and S0_world_after.lua, runner tests/oracle/ui/s0/run_s0.sh).

    python3 tests/oracle/ui/check_s0_start.py [RUN_DIR ...]          (default: the newest run of each case under .local/ui/s0-*)

Rows checked per run (each prints PASS, FAIL or SKIP with the numbers):
  E1  the first firing of the start events comes in the order of LS12 (a subsequence check of the events the probe hooked);
  P1  the player stands at the centre of the start square (the point's x and y plus 0.5), at the point's level, facing south-east (LS9, LS10);
  C1  the chunk window is the grid of LS8 centred on the start chunk (width by the window size, minimum corner, tiles);
  T1  the clock at the new-game event is the sandbox start: year, month, day, hour (LS14);
  T2  the clock's rate over the settled 600 frames follows the day length and the update multiplier (LS23);
  S1  skills, boost map, traits and weight equal the creation model of player-creation PS3 to PS6 for the chosen profession and traits (LS15);
  S2  the statistics at the new-game event are the defaults of player-creation PX1, hands empty, health 100, carry limit 8 and 12 once the first update ran (LS16);
  I1  the starting items: an identity card (or passport) and an empty or one-key key ring, the badge of the professions that get one, the pager of the doctor (LS17);
  Z1  the zombies at the start: none within 15 squares and none in the start building (option value 1), none at all with the option at 6 (LS19);
  W1  the climate reads zero at the new-game event and a live value at the game-start event (LS18).
With `--ours DIR` the rows of our client are read instead (written by `cargo test -p pz-client --test solo_flow` when PZR_S0_ROWS_DIR names DIR: the
same `s0_event` and `s0_snap` lines, the events in the order they fired, the snapshot of the world and the player at the new-game event; DIR may hold one folder
for each run, each is checked) and only the rows the slice can show are checked: E1 over the events it fires (the ones of the content wait for their steps), C1,
T1 and T2 (a live game), W1 (the climate rows), P1, S1, S2 and I1 (the character), and Z1 (the zombies of the first seconds, the snapshot `zombies_at_start`).
Exit status 0: every row passes; 1: a row fails; 3: no run found. Standard library only (reads the install's scripts through check_creation.py).
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "player"))
START_HOURS = {1: 7, 2: 9, 3: 12, 4: 14, 5: 17, 6: 21, 7: 0, 8: 2, 9: 5}   # calendar-climate K: StartTime to hour
EVENT_ORDER = ["OnSpawnRegionsLoaded", "OnPreMapLoad", "OnClimateManagerInit", "OnPreDistributionMerge", "OnDistributionMerge", "OnPostDistributionMerge", "OnInitWorld",
               "OnLoadedTileDefinitions", "OnTemplateTextInit", "OnInitRecordedMedia", "OnLoadRadioScripts", "OnInitGlobalModData", "OnInitSeasons", "OnLoadMapZones",
               "OnLoadedMapZones", "OnPostMapLoad", "OnCreateLivingCharacter", "OnNewGame", "OnGameTimeLoaded", "OnSGlobalObjectSystemInit", "OnCGlobalObjectSystemInit", "OnSave",
               "OnCreateUI", "OnCreatePlayer", "OnSpawnVehicleStart", "OnSpawnVehicleEnd", "OnContainerUpdate", "OnZombieCreate", "OnDeadBodySpawn", "OnClimateTick", "OnGameStart",
               "OnLoad", "EveryTenMinutes", "EveryOneMinute"]
# The events of LS12 the slice does not fire yet: the character (S0.3), the loop's own events (S0.4), the climate (S0.5), vehicles, loot and bodies (omitted).
NOT_FIRED_YET = {"OnCreateLivingCharacter", "OnSpawnVehicleStart", "OnSpawnVehicleEnd", "OnContainerUpdate", "OnZombieCreate", "OnDeadBodySpawn", "OnClimateTick"}
# The clock's minute events come from the stages of a live game (S0.4): a rows folder of a build with no game behind it does not have them.
NOT_FIRED_WITHOUT_THE_LOOP = {"EveryTenMinutes", "EveryOneMinute"}
STAT_DEFAULTS = {"ENDURANCE": 1, "MORALE": 1, "SANITY": 1, "TEMPERATURE": 37}
BADGE_PROFESSIONS = {"parkranger", "policeofficer", "fireofficer"}
TOL_RATE = 0.02


def grid_width(screen_w, screen_h):
    """LS8: the chunk grid width of a window: 13 * min(1, max(w/1920, h/1080)) * 1.5 truncated, made odd, at most 19."""
    scale = min(1.0, max(screen_w / 1920.0, screen_h / 1080.0))
    width = int(13.0 * scale * 1.5 + 1e-9)
    if width % 2 == 0:
        width += 1
    return min(width, 19)


def rows_of(run: Path):
    out = {"events": [], "snaps": {}, "choice": {}, "clock": None}
    for line in (run / "mod_output.jsonl").read_text().splitlines():
        row = json.loads(line)
        if row.get("kind") != "probe":
            continue
        tag, d = row["tag"], row["d"]
        if tag == "s0_event" and not d.get("missing"):
            out["events"].append(d)
        elif tag == "s0_snap":
            out["snaps"][d["tag"]] = d
        elif tag == "s0_choice":
            out["choice"] = d
        elif tag == "s0_clock":
            out["clock"] = d
    return out


def event_order(events, ignore=()):
    """The start events of LS12 that fired, in the order of the list, and whether their first firings came in that order."""
    first = {}
    for e in events:
        first.setdefault(e["name"], e["ms"] if e["ms"] is not None else 0)
    seen = [n for n in EVENT_ORDER if n in first and n not in ignore]
    return seen, all(first[a] <= first[b] for a, b in zip(seen, seen[1:]))


def chunk_window_row(new):
    """Row C1: the chunk window of LS8 around the start chunk for the window of the run. Answers (ok, text)."""
    width = grid_width(new["screen_w"], new["screen_h"])
    cx, cy = int(new["lua_pos_x"] // 8), int(new["lua_pos_y"] // 8)
    want = ((cx - width // 2) * 8, (cx - width // 2 + width) * 8, (cy - width // 2) * 8, (cy - width // 2 + width) * 8, width * 8)
    got = (new["chunk_x_min_tiles"], new["chunk_x_max_tiles"], new["chunk_y_min_tiles"], new["chunk_y_max_tiles"], new["chunk_width_tiles"])
    return want == got, f"window {new['screen_w']}x{new['screen_h']}: grid {width}; tiles (xmin, xmax, ymin, ymax, width) want {want} got {got}"


def row_p1(new):
    """Row P1: the player stands at the centre of the start square, at its level, facing south-east (LS9). Answers (ok, text)."""
    ok = abs(new["x"] - (new["lua_pos_x"] + 0.5)) < 1e-6 and abs(new["y"] - (new["lua_pos_y"] + 0.5)) < 1e-6 and new["z"] == new["lua_pos_z"] and new["dir"] == "SE"
    return ok, f"player ({new['x']}, {new['y']}, {new['z']}) {new['dir']} for the start ({new['lua_pos_x']}, {new['lua_pos_y']}, {new['lua_pos_z']})"


def row_s1(choice, new):
    """Row S1: skills, boost map, traits and weight equal the creation model of PS3 to PS6 for the chosen profession and traits (LS15). Answers (ok, text);
    ok is None (a skipped row) when the model cannot be made."""
    prof = "base:" + choice.get("profession", "unemployed").replace("(default)", "unemployed")
    if prof != "base:unemployed" and not choice.get("profession"):
        return None, "no profession in the choice"
    try:
        import check_creation as cc
        chosen = ["base:" + t for t in choice.get("traits", "").split(",") if t]
        m = cc.model(prof, chosen)
        lv = {}
        for tok in new["perks"].split():
            name, rest = tok.split("=")
            lv[name] = int(rest.split("/")[0])
        have_traits = set(new["traits"].split(",")) if new["traits"] else set()
        ok = lv == m["levels"] and have_traits == set(m["traits"]) and abs(new["weight"] - m["weight"]) < 1e-6 and new["recipes"] >= len(m["recipes"])
        return ok, f"{prof} {chosen}: levels {lv == m['levels']} traits {have_traits == set(m['traits'])} weight {new['weight']} (model {m['weight']}) recipes {new['recipes']} (model {len(m['recipes'])})"
    except Exception as exc:   # the creation model needs the install's scripts
        return None, f"creation model unavailable: {exc}"


def row_s2(new, settled):
    """Row S2: the statistics at the new-game event are the defaults of PX1, hands empty, health 100, carry limit 8 and 12 once the first update ran (LS16)."""
    stats_ok = all(abs(new.get("stat." + k, -1) - v) < 1e-9 for k, v in STAT_DEFAULTS.items())
    zeros = all(abs(new.get("stat." + k, 0)) < 1e-9 for k in ("HUNGER", "THIRST", "FATIGUE", "PAIN", "STRESS", "WETNESS", "ZOMBIE_INFECTION"))
    ok = stats_ok and zeros and new["health"] == 100 and new["maxw"] == 8 and new["primary"] == "nil" and new["secondary"] == "nil" and (not settled or (settled["maxw"] == 12 and settled.get("stat.HUNGER", 0) > 0))
    return ok, f"endurance {new.get('stat.ENDURANCE')} morale {new.get('stat.MORALE')} temperature {new.get('stat.TEMPERATURE')} health {new['health']} carry limit {new['maxw']} then {settled['maxw'] if settled else '-'}"


def row_i1(prof, new):
    """Row I1: the starting items: an identity card (or passport) and a key ring, the badge of the professions that get one, the pager of the doctor (LS17)."""
    inv = new["inv"]
    name = prof.split(":")[1]
    needs = ["Base.IDcard" if "Base.Passport" not in inv else "Base.Passport", "Base.KeyRing"]
    if name in BADGE_PROFESSIONS:
        needs.append("Base.Badge")
    if name == "doctor":
        needs.append("Base.Pager")
    return all(n in inv for n in needs), f"inventory {inv} needs {needs}"


def check_ours(run: Path):
    """Rows E1, C1 and W1 on the rows of our client's build (the other rows need the character and the loop: SKIP). A rows folder may hold only some of
    the lines (the climate rows come from their own test): a row whose lines are missing prints SKIP."""
    r = rows_of(run)
    results = []
    live = r["snaps"].get("live_clock")
    if r["events"]:
        ignored = NOT_FIRED_YET if live else NOT_FIRED_YET | NOT_FIRED_WITHOUT_THE_LOOP
        seen, ordered = event_order(r["events"], ignored)   # the menu's own survivor fires OnCreateLivingCharacter before the screens
        missing = [n for n in EVENT_ORDER if n not in seen and n not in ignored]
        results.append(("E1", "PASS" if ordered and not missing else "FAIL",
                        f"{len(seen)} of {len(EVENT_ORDER)} start events fired, in the order of LS12: {ordered}; missing but due: {missing}"))
    new, start = r["snaps"].get("OnNewGame"), r["snaps"].get("OnGameStart")
    if new and "chunk_x_min_tiles" in new:
        ok, text = chunk_window_row(new)
        results.append(("C1", "PASS" if ok else "FAIL", text))
    elif r["events"]:
        results.append(("C1", "SKIP", "no snapshot of the world after the build"))
    if new and start and "climate.getTemperature" in new and "climate.getTemperature" in start:
        results.append(("W1", "PASS" if new["climate.getTemperature"] == 0 and start["climate.getTemperature"] != 0 else "FAIL",
                        f"temperature {new['climate.getTemperature']} then {start['climate.getTemperature']}"))
    else:
        results.append(("W1", "SKIP", "no climate rows at the new-game and game-start events"))
    results.extend(live_clock_rows(r, live))
    results.extend(character_rows(r, new))
    results.extend(zombie_rows(r))
    return results


def zombie_rows(r):
    """Row Z1 on the snapshot of our client's zombies a few seconds into the game: none at all with the option at 6, and with another option none within 15 squares
    of the player and none in the start building (LS11, LS19). A rows folder with no such snapshot prints SKIP."""
    z = r["snaps"].get("zombies_at_start")
    if not z:
        return [("Z1", "SKIP", "no zombie snapshot in these rows")]
    if z.get("opt.Zombies") == 6:
        return [("Z1", "PASS" if z["zombies"] == 0 else "FAIL", f"option 6: {z['zombies']} zombies")]
    bands = dict(p.split("=") for p in z["zombie_bands"].split())
    ok = bands["within15"] == "0" and bands["in_spawn_building"] == "0"
    return [("Z1", "PASS" if ok else "FAIL", f"option {z.get('opt.Zombies')}: {z['zombies']} zombies, {z['zombie_bands']}")]


def character_rows(r, new):
    """Rows P1, S1, S2 and I1 on the rows of our client's new character (the fields of the stock's probe, taken at the new-game event); a rows folder with no
    character in it prints SKIP."""
    if not new or "x" not in new:
        return [("P1..I1", "SKIP", "no character at the new-game event in these rows")]
    choice = r["choice"]
    prof = "base:" + choice.get("profession", "unemployed").replace("(default)", "unemployed")
    verdict = lambda ok: "PASS" if ok else "FAIL"
    s1_ok, s1_text = row_s1(choice, new)
    return [("P1", *(lambda ok, text: (verdict(ok), text))(*row_p1(new))),
            ("S1", verdict(s1_ok) if s1_ok is not None else "SKIP", s1_text),
            ("S2", *(lambda ok, text: (verdict(ok), text))(*row_s2(new, r["snaps"].get("settled_2")))),
            ("I1", *(lambda ok, text: (verdict(ok), text))(*row_i1(prof, new)))]


def live_clock_rows(r, live):
    """Rows T1 and T2 on the rows of a live game of our client: the clock at the start is the sandbox start (LS14) and its rate over the updates run follows the
    day length and the update multiplier (LS23)."""
    if not live:
        return [("T1", "SKIP", "no live game in these rows"), ("T2", "SKIP", "no live game in these rows")]
    year, month, day = 1993 + live["opt.StartYear"] - 1, live["opt.StartMonth"] - 1, live["opt.StartDay"] - 1
    hour = START_HOURS[live["opt.StartTime"]]
    got = (live["year"], live["month"], live["day"], live["time_of_day"])
    rows = [("T1", "PASS" if got == (year, month, day, hour) else "FAIL", f"clock {got} want {(year, month, day, hour)}")]
    c = r["clock"]
    if not c or not c.get("frames"):
        return rows + [("T2", "SKIP", "no s0_clock row")]
    want = 1.0 / live["minutes_per_day"] / 60.0 * 0.8 / 2.0 * c["frames"]
    rows.append(("T2", "PASS" if abs(c["world_age_hours_delta"] - want) <= TOL_RATE * want else "FAIL",
                 f"{c['frames']} updates: world age +{c['world_age_hours_delta']:.6f} h, model {want:.6f} h"))
    return rows


def check(run: Path):
    r = rows_of(run)
    snaps, results = r["snaps"], []
    new, start, settled = snaps.get("OnNewGame"), snaps.get("OnGameStart"), snaps.get("settled_2")

    def add(row, ok, text):
        results.append((row, "PASS" if ok else "FAIL", text))

    seen, ordered = event_order(r["events"])
    add("E1", ordered and len(seen) >= 30, f"{len(seen)} of {len(EVENT_ORDER)} start events seen, ms monotone in the order of LS12: {ordered}")
    if not new:
        results.append(("P1..", "SKIP", "no OnNewGame snapshot"))
        return results
    add("P1", *row_p1(new))
    add("C1", *chunk_window_row(new))
    year, month, day = 1993 + new["opt.StartYear"] - 1, new["opt.StartMonth"] - 1, new["opt.StartDay"] - 1
    hour = START_HOURS[new["opt.StartTime"]]
    add("T1", (new["year"], new["month"], new["day"], new["time_of_day"]) == (year, month, day, hour),
        f"clock {(new['year'], new['month'], new['day'], new['time_of_day'])} want {(year, month, day, hour)}")
    if r["clock"] and r["clock"].get("frames"):
        c = r["clock"]
        per_update = 1.0 / new["minutes_per_day"] / 60.0 * 0.8 / 2.0     # hours per update at the multiplier 0.8 of 60 updates a second (calendar-climate K2)
        want_delta = per_update * c["frames"]
        add("T2", abs(c["world_age_hours_delta"] - want_delta) <= TOL_RATE * want_delta,
            f"{c['frames']} frames: world age +{c['world_age_hours_delta']:.6f} h, model {want_delta:.6f} h, {c['frames_per_second']:.1f} frames a second")
    else:
        results.append(("T2", "SKIP", "no s0_clock row"))
    choice = r["choice"]
    prof = "base:" + choice.get("profession", "unemployed").replace("(default)", "unemployed")
    s1 = row_s1(choice, new)
    results.append(("S1", "PASS" if s1[0] else "FAIL", s1[1]) if s1[0] is not None else ("S1", "SKIP", s1[1]))
    add("S2", *row_s2(new, settled))
    add("I1", *row_i1(prof, new))
    if start:
        z = start["zombies"]
        if new.get("opt.Zombies") == 6:
            add("Z1", z == 0, f"option 6: {z} zombies")
        else:
            bands = dict(p.split("=") for p in start["zombie_bands"].split())
            add("Z1", bands["within15"] == "0" and bands["in_spawn_building"] == "0", f"{z} zombies, {start['zombie_bands']}")
        add("W1", new["climate.getTemperature"] == 0 and start["climate.getTemperature"] != 0, f"temperature {new['climate.getTemperature']} then {start['climate.getTemperature']}")
    return results


def main(argv):
    if "--ours" in argv:
        return main_ours([a for a in argv if a != "--ours"])
    runs = [Path(a) for a in argv if not a.startswith("-")]
    if not runs:
        newest = {}
        for p in sorted((ROOT / ".local" / "ui").glob("s0-*-2026*")):
            newest[p.name.split("-2026")[0]] = p
        runs = list(newest.values())
    if not runs:
        print("no s0 run found: tests/oracle/ui/s0/run_s0.sh base")
        return 3
    bad = 0
    for run in runs:
        print(run.name)
        for row, verdict, text in check(run):
            print(f"  {row:4} {verdict:5} {text}")
            bad += verdict == "FAIL"
    return 1 if bad else 0


def main_ours(argv):
    given = [Path(a) for a in argv if not a.startswith("-")]
    if not given:
        print("no run folder given: PZR_S0_ROWS_DIR=DIR cargo test -p pz-client --test solo_flow, then check_s0_start.py --ours DIR")
        return 3
    # a folder of runs (what PZR_S0_ROWS_DIR names) stands for the runs in it
    runs = [run for folder in given for run in ([folder] if (folder / "mod_output.jsonl").is_file() else sorted(p for p in folder.glob("*") if (p / "mod_output.jsonl").is_file()))]
    if not runs:
        print("no rows found in the folders given")
        return 3
    bad = 0
    for run in runs:
        print(run.name)
        for row, verdict, text in check_ours(run):
            print(f"  {row:6} {verdict:5} {text}")
            bad += verdict == "FAIL"
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
