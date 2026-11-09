#!/usr/bin/env python3
"""Checker for the area-C probes (boot and flow, events, options, UI sounds).

Usage:  check_C.py <probe run dir> [--census <census run dir>] [--json <out file>]

Reads <run>/mod_output.jsonl (rows of kind "probe" written by the C_*.lua probes), <run>/client.log, <run>/client_options.ini and, when
given (or found as the newest .local/ui/s2-census-*), the census run. Prints one line per rule id:
    PASS | FAIL | NOT-OBSERVED   rule id   measured numbers
The rule ids are those of spec/ui/boot-and-flow.md (B..), events.md (E..), options.md (O..) and ui-sounds.md (U..).
The expectations encode the spec as corrected after the first oracle run (s1-probes-20261108T041734Z-fdcc77).
"""
import glob
import json
import os
import re
import sys
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))

results = []          # (rule, status, message, [ledger ids])


def rec(rule, status, msg, ledger=()):
    results.append((rule, status, msg, list(ledger)))


def check(rule, cond, msg, ledger=()):
    rec(rule, "PASS" if cond else "FAIL", msg, ledger)


def unobserved(rule, why, ledger=()):
    rec(rule, "NOT-OBSERVED", why, ledger)


def load_rows(path):
    rows = []
    with open(path) as f:
        for line in f:
            line = line.strip()
            if line:
                try:
                    rows.append(json.loads(line))
                except ValueError:
                    pass
    return rows


def probes_of(rows):
    """tag -> d for rows written while a C_ script ran (the last row of a tag wins); also ran/failed sets."""
    cur, out, ran, failed = None, {}, set(), set()
    for r in rows:
        k = r.get("kind")
        if k == "script_start":
            cur = r.get("script")
            ran.add(cur)
        elif k == "error" and str(r.get("script", "")).startswith("C_"):
            failed.add(r["script"])
        elif k == "probe" and cur and cur.startswith("C_"):
            out[r["tag"]] = r["d"]
    return out, ran, failed


def eq_list(a, b):
    return list(a) == list(b)


def main():
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return 2
    run = args[0]
    census_dir, json_out = None, None
    if "--census" in args:
        census_dir = args[args.index("--census") + 1]
    if "--json" in args:
        json_out = args[args.index("--json") + 1]
    if census_dir is None:
        found = sorted(glob.glob(os.path.join(ROOT, ".local", "ui", "s2-census-*")))
        census_dir = found[-1] if found else None
    rows = load_rows(os.path.join(run, "mod_output.jsonl"))
    P, ran, failed = probes_of(rows)
    log = open(os.path.join(run, "client.log"), errors="replace").read() if os.path.exists(os.path.join(run, "client.log")) else ""

    def g(tag):
        return P.get(tag)

    # ---------------------------------------------------------------- events: names and dispatch
    d = g("events_table")
    if d:
        probe_events = 4      # PzrC_err, PzrC_ov, PzrC_test, PzrC_unknown made by the probes that ran earlier in the same Lua world
        names = []
        for t in ("event_names_1", "event_names_2", "event_names_3", "event_names_4"):
            names += g(t) or []
        base = [n for n in names if not n.startswith("PzrC_")]
        check("E1", len(base) == 270 and not d["bad"], f"{len(base)} engine and Lua-added names at the menu (spec: 270 = 263 + 7), bad entries {d['bad']}", ["ui.events.dispatch.001", "ui.events.dispatch.002"])
        check("E2", d["onTickKeys"] == ["Add:function", "Remove:function"], f"Events.OnTick keys {d['onTickKeys']}", ["ui.events.dispatch.001"])
    s = g("selected_names")
    if s:
        exp = {"OnExitVehicle": True, "onToggleSearchMode": True, "OnPostFloorSquareDraw": True, "OnRenderUpdate": True, "OnPreGameStart": True, "OnRainStart": True,
               "OnSteamServerResponded": True, "OnUseVehicle": False, "OnForageSpot": False, "OnSteamWorkshopItemCreated": False,
               "GrapplerLetGo": False, "OnPreFillInventoryContextMenuNoItems": False}
        bad = {k: (s.get(k), v) for k, v in exp.items() if s.get(k) != v}
        check("E1b", not bad, f"names present at the menu: mismatches {bad}", ["ui.events.dispatch.002"])
    w = g("world_events")
    if w:
        sel = w["selected"]
        check("E1c", w["count"] - 4 == 272 and sel.get("OnUseVehicle") and sel.get("OnVehicleHorn") and not sel.get("OnForageSpot") and not sel.get("OnForageRequestZone"),
              f"names in a running client game: {w['count'] - 4} (spec: 272 = 270 + OnUseVehicle + OnVehicleHorn); forage events absent; selected {sel}", ["ui.events.dispatch.002"])

    d = g("event_dispatch")
    if d:
        L = ["ui.events.dispatch.003", "ui.events.dispatch.004", "ui.events.dispatch.005", "ui.events.dispatch.008", "ui.events.dispatch.009", "ui.events.dispatch.010"]
        check("E3", d["event_exists"] and d["unknown_before"] and d["unknown_after"] and d["after_second_AddEvent"] == ["A:0"], "AddEvent creates and is idempotent; unknown name is nil until triggered, then exists", ["ui.events.dispatch.010"])
        check("E4a", d["order_dup"] == ["A:0", "B:0", "A:0", "C:0"] and d["after_remove_first"] == ["B:0", "A:0", "C:0"], f"order {d['order_dup']}; after Remove(A) {d['after_remove_first']}", ["ui.events.dispatch.003"])
        check("E4b", all(d[k] is True for k in ("add_nil", "add_table", "add_number", "add_string", "add_hostfunction")) and d["after_nonfunction_adds"] == [], "non-function Add ignored without error", ["ui.events.dispatch.003"])
        check("E4c", d["add_during_dispatch"] == ["adder", "A:0", "N:0"], f"listener added during dispatch runs in the same pass: {d['add_during_dispatch']}", ["ui.events.dispatch.004"])
        check("E5a", d["remove_self"] == ["S", "A:0", "B:0"], f"remove self keeps the next listener: {d['remove_self']}", ["ui.events.dispatch.005"])
        check("E5b", d["remove_earlier"] == ["F:0", "R", "B:0"] and d["remove_earlier_second_pass"] == ["R", "A:0", "B:0"], f"remove an earlier listener skips the next one: {d['remove_earlier']} then {d['remove_earlier_second_pass']}", ["ui.events.dispatch.005"])
        check("E8", d["types"] == ["number", "boolean", "string", "table", "7", "nil"] and d["shared_table"] == ["1"], f"argument types {d['types']}, shared table {d['shared_table']}", ["ui.events.dispatch.008"])
        check("E9a", d["global_0_to_4"] == [0, 1, 2, 3, 4] and d["manager_0_to_8"] == list(range(9)), f"global 0..4 args {d['global_0_to_4']}, manager 0..8 args {d['manager_0_to_8']}", ["ui.events.dispatch.009"])
    else:
        unobserved("E3-E9a", "C_event_dispatch.lua produced no row", ["ui.events.dispatch.003"])
    d = g("event_trigger_overload")
    if d:
        check("E9b", d["ok4"] and d["n4"] == 4 and not d["ok5"] and "No implementation found" in d["err5"], f"4 args ok, 5 args raise: {d['err5'][:80]}", ["ui.events.dispatch.009"])
    d = g("event_error_listener")
    if d:
        check("E7", d["first"] == ["g1", "bad", "g2"] and d["second"] == ["g1", "bad", "g2"] and d["first_ok"] and d["second_ok"] and log.count("PzrC_error expected") >= 2,
              f"listeners after the failing one still run, failing one stays: {d['first']} / {d['second']}; error logged {log.count('PzrC_error expected')} times in client.log", ["ui.events.dispatch.007"])
    check("E3b", 'LuaEventManager: adding unknown event "PzrC_unknown"' in log, "log line for an unknown event name present in client.log", ["ui.events.dispatch.010"])
    unobserved("E6", "needs a non-main-thread firing; no probe can produce one (queue rule stays source-only)", ["ui.events.dispatch.006"])
    unobserved("E10-E11", "reset and hot reload cannot be observed from inside the old Lua world", ["ui.events.dispatch.011", "ui.events.dispatch.012"])

    # ---------------------------------------------------------------- clock events
    cm, ct, cmid, cf = g("clock_minute"), g("clock_ten"), g("clock_midnight"), g("clock_fast")
    if ct and cmid:
        ev_t = [e[0] for e in ct["events"] if e[1] == ct["events"][-1][1]]
        ev_m = [e[0] for e in cmid["events"] if e[1] == cmid["events"][-1][1]]
        ok = ev_t == ["EveryTenMinutes", "EveryOneMinute"] and ev_m == ["EveryDays", "EveryHours", "EveryTenMinutes", "EveryOneMinute"] and cmid["day_after"] == cmid["day_before"] + 1
        check("E13a", ok and all(e[2] == 0 for e in ct["events"] + cmid["events"]),
              f"10:10 crossing {ev_t}; midnight crossing {ev_m}; day {cmid['day_before']} to {cmid['day_after']}; EveryDays sees the new day {cmid['events'][-4][5]}; no arguments", ["ui.events.dispatch.014"])
        first_set = [e[0] for e in cmid["events"] if e[1] == cmid["events"][0][1]]
        check("E13b", first_set == ["EveryTenMinutes", "EveryOneMinute"], f"setting the time of day (10:10 to 23:59) fires {first_set} at the next update and no EveryHours", ["ui.events.dispatch.014"])
    if cm:
        evs = [e[0] for e in cm["events"]]
        last = [e[0] for e in cm["events"] if e[1] == cm["events"][-1][1]]
        if "events" in cm and cm["tod_after"] >= 10.0:
            check("E13c", last == ["EveryHours", "EveryTenMinutes", "EveryOneMinute"] or last == ["EveryHours", "EveryOneMinute"] or "EveryHours" in last,
                  f"crossing 10:00 at speed 1 fired {last}", ["ui.events.dispatch.014"])
        else:
            unobserved("E13c", f"the wait covered {cm['tod_after'] - cm['from']:.4f} h and never reached 10:00 (run 1 started 3.7 s too early; probe fixed to start at 9.9986)", ["ui.events.dispatch.014"])
    if cf:
        if "minutes_passed" in cf:
            n = cf["counts"].get("EveryOneMinute", 0)
            check("E13d", cf["updates"] > 0 and n <= cf["updates"] and cf["minutes_passed"] > 2 * n,
                  f"multiplier 1000: {cf['minutes_passed']:.0f} game minutes in {cf['updates']} updates gave {n} EveryOneMinute (at most one per update, no catch-up)", ["ui.events.dispatch.014"])
        else:
            unobserved("E13d", f"no catch-up observed: setGameSpeed(3) leaves the clock multiplier at 1 (age advanced {cf['age_hours']:.4f} h in 120 frames); the probe now sets the multiplier directly", ["ui.events.dispatch.014"])

    # ---------------------------------------------------------------- flow: menu
    d = g("menu_flags")
    if d:
        check("B-menu", (not d["ingame"]) and (not d["paused"]) and d["speed"] == 0 and d["version"] == "42.22.0 e013dbb529" and d["version_number"] == "42.22" and d["game_and_build"] == "42.22.0" and (d["major"], d["minor"]) == (42, 22),
              f"menu: ingame {d['ingame']}, paused {d['paused']}, getGameSpeed {d['speed']} (no speed control yet), version {d['version']}, mode {d['game_mode']}", ["ui.options.version.001", "ui.boot.pause.001"])
    d = g("latest_save")
    w = g("world_state")
    if d and w:
        ls = w["latest"]
        check("B10", d["n"] == 0 and re.match(r"^\d{4}-\d\d-\d\d_\d\d-\d\d-\d\d$", ls[0] or "") and ls[1] == "Apocalypse", f"getLatestSave: empty before any game ({d['n']} lines); after a solo start {ls}", ["ui.boot.latestsave.001"])
    d = g("menu_frame_events")
    if d:
        c = d["counts"]
        seq = [s.split("@")[0] for s in d["firstSeq"]]
        # the mod's own frame counter ticks in a listener registered before ours on OnRenderTick, so the sequence repeats FETick, Pre, Post, RenderTick
        order = []
        for n in seq[:16]:
            if n not in order or n == seq[0]:
                pass
        pos = {n: i for i, n in enumerate(seq[:8])}
        in_order = seq[1:5] == ["OnFETick", "OnPreUIDraw", "OnPostUIDraw", "OnRenderTick"] or seq[:4] == ["OnFETick", "OnPreUIDraw", "OnPostUIDraw", "OnRenderTick"]
        check("B6", c["OnFETick"] == 180 and c["OnTick"] == 0 and c["OnTickEvenPaused"] == 0 and c["OnPostRender"] == 0 and c["OnPlayerUpdate"] == 0 and in_order and
              d["firstArgs"][1][1:] == [1, "0", "number"], f"menu, {d['frames']} frames: FETick {c['OnFETick']}, Pre/Post {c['OnPreUIDraw']}/{c['OnPostUIDraw']}, RenderTick {c['OnRenderTick']}, no OnTick/OnTickEvenPaused/OnPostRender; FETick(0.0); order per frame FETick, Pre, Post, RenderTick", ["ui.boot.menu.002", "ui.boot.frame.001", "ui.boot.rendertick.001"])
        check("B22m", c["OnPreUIDraw"] == c["OnPostUIDraw"] == c["OnFETick"], f"menu: Pre {c['OnPreUIDraw']} = Post {c['OnPostUIDraw']} = frames", ["ui.boot.uifbo.001"])
    d = g("menu_frame_rate")
    if d:
        check("B20", d["cap"] == 60 and not d["uncapped"] and abs(d["per_s"] - 60) <= 1.5 and not d["vsync"], f"{d['fetick']} updates in {d['ms']} ms = {d['per_s']:.2f}/s with cap {d['cap']}, uncapped {d['uncapped']}, avg {d['avg_fps']}", ["ui.boot.cap.001"])
        check("B22b", d["ui_fbo"] and d["ui_fps"] == 60 and d["ui_render_fps_option"] == 60, f"uiRenderOffscreen {d['ui_fbo']}, uiRenderFPS {d['ui_render_fps_option']}: UI draws every frame at 60 fps", ["ui.boot.uifbo.001"])
    # ---------------------------------------------------------------- flow: in game
    d = g("world_frame_order")
    if d:
        pc = d["per300"]
        seq = d["seq"]
        names = [s[0] for s in seq]
        # one pass: update part (TickEvenPaused, PlayerUpdate, ZombieUpdate*, Tick) then draw part (PostRender, Pre, Post, RenderTick)
        start = names.index("OnTickEvenPaused")
        upd = []
        for n in names[start:]:
            upd.append(n)
            if n == "OnTick":
                break
        shape_ok = upd[0] == "OnTickEvenPaused" and upd[-1] == "OnTick" and upd[1:-1].count("OnPlayerUpdate") == 1 and all(x in ("OnZombieUpdate", "OnPlayerUpdate") for x in upd[1:-1])
        draw = names[:start]
        draw_ok = draw == ["OnPostRender", "OnPreUIDraw", "OnPostUIDraw", "OnRenderTick"]
        t_even = [s[2] for s in seq if s[0] == "OnTickEvenPaused"]
        t_tick = [s[2] for s in seq if s[0] == "OnTick"]
        n = min(len(t_even), len(t_tick))
        same = t_even[:n] == t_tick[:n] and all(t_even[i + 1] == t_even[i] + 1 for i in range(len(t_even) - 1))
        check("B21", shape_ok and same and pc["OnTick"] == pc["OnTickEvenPaused"] == pc["OnPlayerUpdate"] == 300, f"update part TickEvenPaused, then one OnPlayerUpdate among {upd.count('OnZombieUpdate')} OnZombieUpdate (the player sits at position {upd.index('OnPlayerUpdate')} of the list), then OnTick; counts: OnTick = OnTickEvenPaused = OnPlayerUpdate = {pc['OnTick']}/300 frames; arg of both {t_even[:3]}.. equal and +1 per update; {pc['OnZombieUpdate']} zombie updates", ["ui.boot.update.001"])
        check("B22", draw_ok and pc["OnPostRender"] == pc["OnPreUIDraw"] == pc["OnPostUIDraw"] == 300, f"draw part {draw}; counts PostRender {pc['OnPostRender']}, Pre {pc['OnPreUIDraw']}, Post {pc['OnPostUIDraw']}", ["ui.boot.draw.001"])
        check("B23", pc["OnRenderTick"] == 300, f"OnRenderTick in a game: {pc['OnRenderTick']} of 300 frames (the flag is set true again by a handler that runs at game start)", ["ui.boot.rendertick.001"])
        check("B20g", abs(d["frames"] * 1000.0 / d["ms"] - 60) <= 1.5, f"{d['frames']} frames in {d['ms']} ms in game = {d['frames'] * 1000.0 / d['ms']:.2f}/s", ["ui.boot.cap.001"])
    d = g("paused")
    if d:
        dl = d["delta60"]
        check("B7p", d["paused"] and d["speed"] == 0 and dl["OnTick"] == 0 and dl["OnPlayerUpdate"] == 0 and dl["EveryOneMinute"] == 0 and dl["OnTickEvenPaused"] == 60 and dl["OnPreUIDraw"] == 60 and d["first_args"] == ["0"] * 5 and not d["clock_moved"],
              f"paused 60 frames: OnTick {dl['OnTick']}, OnPlayerUpdate {dl['OnPlayerUpdate']}, OnTickEvenPaused {dl['OnTickEvenPaused']} with args {d['first_args'][:2]}, UI draws {dl['OnPreUIDraw']}, clock moved {d['clock_moved']}", ["ui.boot.pause.001"])
    d = g("running")
    if d:
        dl = d["delta60"]
        check("B7r", not d["paused"] and dl["OnTick"] == 60 and dl["OnTickEvenPaused"] == 60, f"after speed 1: OnTick {dl['OnTick']}/60", ["ui.boot.pause.001"])
    d = g("speeds")
    if d:
        check("B-speeds", [x[1] for x in d] == [2, 3, 4, 1] and all(x[2] == 1 for x in d), f"setGameSpeed(2,3,4,1) gives getGameSpeed {[x[1] for x in d]} and clock multiplier {[x[2] for x in d]}: the Lua call never changes the multiplier (only the speed buttons do)", ["ui.boot.speeds.001"])
    w = g("world_state")
    if w:
        check("B17", w["ingame"] and w["player"] and w["players"] == 1 and w["speed"] == 1 and not w["paused"], f"in game: ingame {w['ingame']}, player index {w['player_index']}, speed {w['speed']}, mode {w['mode']}", ["ui.boot.ingame.001"])

    # ---------------------------------------------------------------- client log: start-up order, loading
    order = ["Loading Mods", "Loading Translations", "texturepack: loading UI", "Loading Scripts", "Loading Clothing", "Loading Lua", "OnLoadSoundbanks", "texturepack: loading Tiles2x", "Loading models and animations", "Game booting", "STATE: exit zombie.gameStates.TISLogoState", "STATE: exit zombie.gameStates.TermsOfServiceState"]
    pos = [log.find(s) for s in order]
    check("B1", all(p >= 0 for p in pos) and pos == sorted(pos), f"client.log start-up lines in the order of B1 ({sum(p >= 0 for p in pos)}/{len(order)} found)", ["ui.boot.start.001"])
    seq = ["STATE: exit zombie.gameStates.MainScreenState", "STATE: exit zombie.gameStates.LoadingQueueState", "triggerEvent OnInitWorld", "triggerEvent OnLoadedTileDefinitions", "triggerEvent OnLoadedMapZones", "triggerEvent OnGameTimeLoaded", "game loading took", "STATE: exit zombie.gameStates.GameLoadingState"]
    pos = [log.find(s) for s in seq]
    check("B13", all(p >= 0 for p in pos) and pos == sorted(pos), f"client.log loading lines in order ({sum(p >= 0 for p in pos)}/{len(seq)} found)", ["ui.boot.loading.001", "ui.boot.loading.002"])
    check("B2w", 'require("ISUI/ISInventoryPaneContextMenu") failed' in log and "recursive require()" in log, "client.log shows require(...) failed and recursive require() warnings", ["ui.boot.luaerror.001"])
    check("O15w", log.count("relative paths not allowed") >= 2, f"'relative paths not allowed' logged {log.count('relative paths not allowed')} times for the two '..' calls", ["ui.options.files.001"])

    # ---------------------------------------------------------------- options
    d = g("options_ranges")
    if d:
        m = {r[0]: r[1:] for r in d}
        ok = (m["getOptionBloodDecals"][1:5] == ["11->10", "-1->10", "10->10", "0->0"] and "5.9->5" in m["getOptionBloodDecals"] and "7->6" in m["getOptionFontSize"] and "0->6" in m["getOptionFontSize"]
              and "Huge->Small" in m["getOptionTooltipFont"] and "small->Small" in m["getOptionTooltipFont"] and "Large->Large" in m["getOptionTooltipFont"] and "10.5->0" in m["getOptionChatFadeTime"] and "9->60" in m["getOptionUIRenderFPS"] and "121->60" in m["getOptionUIRenderFPS"])
        check("O3", ok, "out-of-range integers, doubles and wrong-case enum texts are rejected (value unchanged), 5.9 becomes 5, edge values accepted, all restored", ["ui.options.parse.001"])
    d = g("options_roundtrip")
    if d:
        bad = [r[0] for r in d if r[1] != r[3] or r[1] == r[2]]
        check("O5r", not bad, f"{len(d)} option set/get/restore round trips, mismatches {bad}", ["ui.options.table.001", "ui.options.accessor.003"])
    d = g("screen_filter")
    if d:
        check("O7f", d["filter"] == "9728", f"getScreenFilter = {d['filter']} for nearest", ["ui.options.accessor.003"])
    d = g("options_side_effects")
    if d:
        a = [float(x) for x in d["iso_cursor_alpha"]]
        check("O8a", all(abs(x - y) < 1e-6 for x, y in zip(a, [0, .05, .1, .15, .3, .5, .75])), f"getIsoCursorAlpha 0..6 = {[round(x, 3) for x in a]}", ["ui.options.accessor.002"])
        check("O8b", [float(x) for x in d["prone_range"]] == [-1, 1.5, 2, 2.5, 3], f"getIgnoreProneZombieRange 1..5 = {d['prone_range']}", ["ui.options.accessor.002"])
        check("O8c", d["font_size_real"] == ["1", "2", "3", "4", "5", "1"] and d["screen_h"] == 720, f"getOptionFontSizeReal for sizes 1..6 at height {d['screen_h']} = {d['font_size_real']} (6 maps to 1: floor((720-1080)/132)+1 clamped to 0)", ["ui.options.accessor.002"])
        check("O8d", d["reload_difficulty_after_set1"] == 2 and d["progress_bar_after_set_false"] is True, f"constant getters: reload difficulty {d['reload_difficulty_after_set1']}, progress bar {d['progress_bar_after_set_false']}", ["ui.options.accessor.001"])
        check("O8e", d["simple_clothing"] == ["false/false", "false/true", "true/true"], f"isOptionSimpleClothingTextures for 1..3 = {d['simple_clothing']}", ["ui.options.accessor.002"])
        check("O9", d["option_count"] == 136 and d["option0"] == "reticleMode=0:integer", f"getOptionCount {d['option_count']}, option 0 {d['option0']}", ["ui.options.accessor.005", "ui.options.table.001"])
        unobserved("O7v", "the client was run with sound off (dummy sound manager: volumes read 0 and isUiSoundMuted is absent), so the volume group effects and the ambient rule are not observable", ["ui.options.sound.001"])
    d = g("cache_files")
    if d:
        check("O16", d["keysB42.ini"] and d["screenresolution.ini"] and d["saved_outfits.txt"] and d["saved_builds.txt"] and not d["keys.ini"] and not d["ModOptions.ini"] and not d["host.ini"], f"files at the menu: {[k for k, v in d.items() if v]}", ["ui.options.files.003", "ui.options.files.002"])
    d = g("keys_file")
    if d:
        check("O14", d["first"] == "VERSION=2" and d["lines"] == 95 and d["sections"][:4] == ["[Player Control]", "[Combat]", "[Vehicle]", "[UI]"], f"keysB42.ini: {d['lines']} lines, first {d['first']}, {len(d['sections'])} sections", ["ui.options.keys.002"])
    d = g("screen_modes")
    if d:
        check("O11", d["n"] >= 8 and d["first10"][:3] == ["[320 x 200]", "[320 x 240]", "[640 x 350]"], f"getScreenModes: {d['n']} entries, first {d['first10'][:3]}", ["ui.options.resolution.002"])
    d = g("file_api")
    if d:
        ok = d["create_write"] and d["lines_after_append"] == 3 and d["line3"] == "three" and d["lines_after_truncate"] == 1 and d["dotdot_writer"] == "nil" and d["dotdot_reader"] == "nil" and d["ext_bin_writer"] == "nil" and d["ext_lua_writer"] == "nil" and d["reader_missing_nocreate"] == "nil" and d["reader_missing_create"] and d["created_exists"] and d["subdir_writer"] and d["subdir_exists"]
        check("O15", ok, "file API: create, append (3 lines), truncate (1 line), '..' refused, extensions bin and lua refused, missing reader nil / created, sub folders made", ["ui.options.files.001"])
    d = g("server_list")
    s = g("sandbox_presets")
    if d and s:
        check("O16b", d["n"] == 0 and d["file"] == "ServerList.txt" and s["n"] == 0, f"fresh profile: server list {d['n']}, getServerListFile {d['file']}, sandbox presets {s['n']}", ["ui.options.files.002"])
    # the stock file written by this run
    opt = os.path.join(run, "client_options.ini")
    if os.path.exists(opt):
        lines = open(opt).read().replace("\r\n", "\n").split("\n")
        kv = [l.split("=", 1) for l in lines if "=" in l]
        keys = [k for k, _ in kv]
        rest = keys[1:]
        sorted_ok = rest == sorted(rest, key=str.lower)
        spec = open(os.path.join(ROOT, "spec", "ui", "options.md")).read()
        table = re.findall(r"^\| `([^`]+)` \| (\w+) \| ([^|]*) \|", spec, re.M)
        tkeys = {t[0] for t in table}
        missing = sorted(tkeys - set(keys) - {"controller", "macosIgnoreMouseWheelAcceleration", "macosMapHorizontalMouseWheelToVertical"})
        extra = sorted(set(keys) - tkeys - {"version"})
        check("O1", keys[0] == "version" and dict(kv)["version"] == "8" and sorted_ok and not missing and not extra and not open(opt).read().endswith("\n"),
              f"options.ini: first key {keys[0]}=8, {len(keys)} lines sorted ignoring case: {sorted_ok}, missing from file {missing}, not in table {extra}, no final line end: {not open(opt).read().endswith(chr(10))}", ["ui.options.file.001", "ui.options.table.001"])
        # values within the ranges of the table
        bad = []
        vals = dict(kv)
        for key, kind, rng in table:
            if key not in vals:
                continue
            v = vals[key]
            m = re.match(r"(-?[\d.]+) to (-?[\d.]+)$", rng.strip())
            if kind in ("integer", "double") and m:
                try:
                    if not (float(m.group(1)) <= float(v) <= float(m.group(2))):
                        bad.append(key)
                except ValueError:
                    bad.append(key)
            elif kind == "boolean" and v not in ("true", "false"):
                bad.append(key)
            elif kind == "string" and rng.startswith("one of"):
                if v not in [x.strip() for x in rng.strip()[7:].split(",")]:
                    bad.append(key)
        check("O3t", not bad, f"stock values inside the table's ranges and value lists, outliers {bad}", ["ui.options.table.001", "ui.options.table.002"])
        check("O4", vals.get("uncappedFPS") == "false" and vals.get("frameRate") == "60", f"uncappedFPS={vals.get('uncappedFPS')}, frameRate={vals.get('frameRate')}", ["ui.options.file.003"])

    # ---------------------------------------------------------------- sounds (sound disabled in this client)
    d = g("ui_sound_calls")
    if d:
        check("U1d", d["known_type"] == "number" and d["unknown"] == 0 and d["empty"] == 0 and d["nilname"] == 0 and not d["known_nonzero"] and d["muted_initial"] == "ERR",
              "with sound off the dummy sound manager returns the number 0 for every name (known, unknown, empty, nil) and has no isUiSoundMuted", ["ui.sounds.play.001"])
        unobserved("U1-U8", "the oracle client ran with sound disabled (dummy sound manager); handles, mute flag, emitter and instance rules need a run with the audio engine (kept source-only)",
                   ["ui.sounds.play.002", "ui.sounds.mute.001", "ui.sounds.handle.001", "ui.sounds.volume.001", "ui.sounds.engine.001", "ui.sounds.engine.002"])

    # ---------------------------------------------------------------- census
    if census_dir and os.path.exists(os.path.join(census_dir, "mod_output.jsonl")):
        crow = load_rows(os.path.join(census_dir, "mod_output.jsonl"))
        tot, per = Counter(), {}
        span = {}
        sigs = defaultdict(list)
        for r in crow:
            if r.get("kind") == "census":
                ev = r.get("ev")
                if isinstance(ev, dict):
                    per[r["ph"]] = per.get(r["ph"], Counter()) + Counter(ev)
                    span[r["ph"]] = span.get(r["ph"], 0) + r.get("span_ms", 0)
                    tot.update(ev)
                es = r.get("evsigs")
                if isinstance(es, dict):
                    for k, v in es.items():
                        for sg in v:
                            if sg not in sigs[k]:
                                sigs[k].append(sg)
        h = per.get("hud_idle")
        if h:
            check("C-hud", h["OnTick"] == h["OnTickEvenPaused"] == h["OnPlayerUpdate"] and h["OnPostRender"] in (h["OnTick"], h["OnTick"] + 1) and h["OnPreUIDraw"] >= h["OnTick"] - 1,
                  f"census hud_idle {span['hud_idle']} ms: OnTick {h['OnTick']}, OnTickEvenPaused {h['OnTickEvenPaused']}, OnPostRender {h['OnPostRender']}, UI draws {h['OnPreUIDraw']}, OnRenderTick {h['OnRenderTick']} ({h['OnTick'] * 1000.0 / span['hud_idle']:.1f}/s)", ["ui.boot.update.001"])
        pm = per.get("pause_menu")
        if pm:
            check("C-pause", pm["OnTickEvenPaused"] > pm["OnTick"] and pm["OnPlayerUpdate"] == pm["OnTick"], f"census pause_menu: OnTickEvenPaused {pm['OnTickEvenPaused']} > OnTick {pm['OnTick']} (= OnPlayerUpdate {pm['OnPlayerUpdate']})", ["ui.boot.pause.001"])
        bt = per.get("boot")
        if bt:
            check("C-boot", all(bt[k] == 1 for k in ("OnGameBoot", "OnLoadSoundBanks", "OnGameStateEnter", "OnMainMenuEnter", "OnResolutionChange")) and sigs["OnGameStateEnter"] == ["u:TermsOfServiceState"] and sigs["OnResolutionChange"] == ["i,i,i,i"],
                  f"census boot: once each OnGameBoot, OnLoadSoundBanks, OnGameStateEnter({sigs['OnGameStateEnter']}), OnMainMenuEnter, OnResolutionChange; also OnChallengeQuery {bt['OnChallengeQuery']}, OnCreateSurvivor {bt['OnCreateSurvivor']}", ["ui.boot.start.001", "ui.boot.terms.001", "ui.boot.menu.001"])
        ld = per.get("screen_appearance")
        if ld:
            once = ["OnPreMapLoad", "OnPreDistributionMerge", "OnDistributionMerge", "OnPostDistributionMerge", "OnInitWorld", "OnLoadedTileDefinitions", "OnTemplateTextInit", "OnInitRecordedMedia", "OnLoadRadioScripts", "OnInitGlobalModData", "OnInitSeasons", "OnLoadMapZones",
                    "OnLoadedMapZones", "OnPostMapLoad", "OnGameTimeLoaded", "OnSGlobalObjectSystemInit", "OnCGlobalObjectSystemInit", "OnNewGame", "OnCreateUI", "OnCreatePlayer", "OnGameStart", "OnSave", "OnClimateManagerInit"]
            bad = [k for k in once if ld[k] != 1]
            check("C-load", not bad and tot["OnLoad"] == 1, f"census loading phase: each world-load event once (not once: {bad}); OnLoad total {tot['OnLoad']}; OnSpawnRegionsLoaded total {tot['OnSpawnRegionsLoaded']}", ["ui.events.dispatch.013", "ui.boot.loadexit.001", "ui.boot.ingame.001"])
        # order of the first firings (evseq rows, written by the census mod)
        best = []
        for r in crow:
            if r.get("kind") == "evseq" and len(r.get("seq", [])) > len(best):
                best = r["seq"]
        if best:
            names_seq = []
            for s in best:
                if s[0] not in names_seq:
                    names_seq.append(s[0])
            expect = ["OnLoadSoundBanks", "OnGameBoot", "OnGameStateEnter", "OnMainMenuEnter", "OnSpawnRegionsLoaded", "OnPreMapLoad", "OnClimateManagerInit", "OnPreDistributionMerge", "OnDistributionMerge",
                      "OnPostDistributionMerge", "OnInitWorld", "OnLoadedTileDefinitions", "OnTemplateTextInit", "OnInitRecordedMedia", "OnLoadRadioScripts", "OnInitGlobalModData", "OnInitSeasons", "OnLoadMapZones",
                      "preAddForageDefs", "preAddSkillDefs", "preAddCatDefs", "preAddZoneDefs", "preAddItemDefs", "onAddForageDefs", "OnLoadedMapZones", "OnPostMapLoad", "OnNewGame", "OnGameTimeLoaded",
                      "OnSGlobalObjectSystemInit", "OnCGlobalObjectSystemInit", "OnSave", "OnCreateUI", "OnCreatePlayer"]
            pos = [names_seq.index(n) if n in names_seq else -1 for n in expect]
            check("E12", all(p_ >= 0 for p_ in pos) and pos == sorted(pos), f"evseq first-firing order for a new solo game matches the spec list ({sum(p_ >= 0 for p_ in pos)}/{len(expect)} found, {len(best)} firings recorded)", ["ui.events.dispatch.013", "ui.boot.loadexit.001", "ui.boot.loading.002"])
            nm = [s[0] for s in best]
            if "OnGameStart" in nm and "OnLoad" in nm:
                check("B17o", nm.index("OnCreatePlayer") < nm.index("OnGameStart") < nm.index("OnLoad"), "OnCreatePlayer, OnGameStart, OnLoad in that order", ["ui.boot.ingame.001"])
            else:
                unobserved("B17o", f"OnGameStart and OnLoad are beyond the {len(best)}-entry cap of the evseq row (the per-square load events fill it); raise the cap or skip the load events", ["ui.boot.ingame.001"])
        never = [r[0] for r in re.findall(r"^\| `(\w+)` \| [^|]+ \| (-) \|", open(os.path.join(ROOT, "spec", "ui", "events.md")).read(), re.M)]
        fired = [n for n in never if tot[n]]
        check("E14", not fired, f"{len(never)} events listed as never fired; fired in the census run: {fired}", ["ui.events.dispatch.015"])
        unobs = []
        for ev, sg in sigs.items():
            pass
        for r in results:
            pass
    else:
        unobserved("C-*", "no census run found (give --census <dir>)")

    # ---------------------------------------------------------------- core and misc names (spec core-and-misc-api.md)
    d = g("core_modes")
    if d:
        check("N1", not any(v is True for v in d.values()) and "ERR" not in d.values(), f"mode globals in the oracle client: {d}", ["ui.core.mode.001"])
    d = g("core_platform")
    if d:
        check("N2", d["steam"] is False and d["deck"] is False and d["mac"] is False and d["sep"] == "/" and d["quit_cooldown"] is False, f"platform: {d}", ["ui.core.platform.001", "ui.core.cooldown.001"])
    d = g("core_misc")
    if d:
        check("N4", d["zoom_levels"] == [250, 225, 200, 175, 150, 125, 100, 75, 50, 25] and d["bullet"] == "1.0.0.28", f"zoom levels {d['zoom_levels']}, bullet {d['bullet']}", ["ui.core.core.001"])
        check("N5", d["mic_indicator"] == 0 and d["mic_error"] is True and d["server_voip"] is True, f"voice members with voice off (server flag true in solo): indicator {d['mic_indicator']}, error {d['mic_error']}, server {d['server_voip']}", ["ui.core.voice.001"])
    d = g("selected_map")
    if d:
        check("N4b", d["after"] == "PzrC_map", f"setSelectedMap stores: {d['after']}", ["ui.core.core.001"])
    d = g("perf")
    if d:
        check("N6", d["cone_clamp"] == ["-3->0", "0->0", "5->5", "9->5"], f"view cone clamp {d['cone_clamp']}, restored {d['restored']}, ui fps {d['ui']}, flags {d['sys_uncapped']}/{d['sys_adv_sound']}", ["ui.core.perf.001"])
    d = g("sandbox_misc")
    if d:
        check("N7", d["same"] and d["spam"] is False and d["unknown"] == "nil" and d["load_missing"] is True, f"sandbox object: same {d['same']}, spam {d['spam']}, unknown option {d['unknown']}, missing preset returns {d['load_missing']}", ["ui.core.sandbox.001", "ui.core.sandbox.002"])
        if "csv" in d:
            check("N7b", d["csv"] == ["[a]", "[b]", "[c]", "[d]", "[]"] or sorted(d["csv"]) == sorted(["[a]", "[b]", "[c]", "[d]", "[]"]), f"csv set {d['csv']}", ["ui.core.sandbox.001"])
        sh = {r[0]: r for r in d["shut"]}
        check("N9b", sh[2][2] == 29 and sh[3][2] == 59 and sh[5][2] == 359 and sh[2][4] == 29, f"upper bounds excluded: maxima {sh[2][2]}, {sh[3][2]}, {sh[5][2]} over 400 draws for ranges ending at 30, 60, 360", ["ui.core.sandbox.003"])
        ok = sh[2][1] >= 0 and sh[2][2] <= 29 and sh[2][3] >= 14 and sh[2][4] <= 29 and sh[7][1] >= 60 and sh[7][2] <= 179 and sh[9][1] == 2147483647 and sh[1][1] == -1
        check("N9", ok, f"shutoff draws min/max per choice: {d['shut']}", ["ui.core.sandbox.003"])
    d = g("active_mods")
    if d:
        check("N10", d["new_empty"] and d["same_object"] and d["blank"] in ("ERR", "nil"), f"ActiveMods: new list empty {d['new_empty']}, same object for equal ids {d['same_object']}, blank id {d['blank']}", ["ui.core.mods.001"])
    d = g("map_groups")
    if d:
        check("N11", d["n"] == 1 and len(d["group0"]) == 11 and d["group0"][-1] == "Muldraugh, KY" and d["bad_index"] == "nil", f"{d['n']} map group of {len(d['group0'])} folders, last {d['group0'][-1]}; bad index returns nothing (logged)", ["ui.core.map.001"])
    d = g("map_info")
    if d and d["found"]:
        check("N12", d["unknown"] == "nil" and {"description", "dir", "lots", "title", "zoomX", "zoomY", "zoomS"} <= set(d["keys"]), f"getMapInfo keys {d['keys']} (a nil field is absent), unknown map nil", ["ui.core.map.002"])
        if len(d["lots"]) < 2:
            unobserved("Q210", f"the installed map has {len(d['lots'])} lot entries; the one-entry quirk needs a map folder with two lot lines (a mod map); stays source-only", ["ui.core.map.002b"])
    d = g("map_misc")
    if d:
        check("N13", d["sanitize"] == "_abcdefghi_j_" and d["save_missing"] is False and d["file_ok"] is True and d["file_missing"] is False, f"sanitizeWorldName -> {d['sanitize']!r}, save missing {d['save_missing']}, file ok {d['file_ok']}, file missing {d['file_missing']}, online {d['online']}", ["ui.core.map.003"])
    d = g("table_helpers")
    if d:
        check("N14", d["deep"] and d["key"] == "v" and d["merged"] == [1, 2, 3] and d["to_filled"] == [True, 2], f"copyTable/mergeTable: {d}", ["ui.core.lua.001"])
    d = g("types")
    if d:
        check("N15", d["t_table"] == "table" and d["t_tab_type"] == "Foo" and d["t_num"] == "number" and d["inst_core"] is True and d["inst_nil"] is False and d["inst_unknown"] is False and d["is_table"] is True and d["is_table_n"] is False,
              f"typeof/instanceof/isTable: {d}", ["ui.core.lua.002"])
    d = g("string_sort")
    if d:
        check("N16", d["ab"] is False and d["ba"] is True and d["eq"] is False and d["cmp_not"] is True, f"string.sort: a,b {d['ab']}; b,a {d['ba']}; equal {d['eq']}; mixed B,a {d['mixed']}", ["ui.core.lua.003"])
    d = g("survival_guide_count")
    if d:
        check("N17", d["n"] == 96, f"survival guide entries: {d['n']}", ["ui.core.guide.001"])
    d = g("audio_condition")
    if d:
        check("N18a", d["play_local_value"] == 0 and d["after2"] == 2 and d["after_neg"] == 0 and d["broken0"] is True and d["after_big"] == d["cmax"], f"setConditionNoSound: 2->{d['after2']}, -5->{d['after_neg']} broken {d['broken0']}, big->{d['after_big']} (max {d['cmax']}); playSoundLocal returns {d['play_local']}", ["ui.core.audio.004"])

    # ---------------------------------------------------------------- not run / failed probes
    for name in ("C_menu_boot_order.lua", "C_menu_event_names.lua", "C_menu_frame_events.lua", "C_menu_frame_rate.lua", "C_event_dispatch.lua", "C_event_error_listener.lua", "C_event_trigger_overload.lua",
                 "C_options_roundtrip.lua", "C_options_ranges.lua", "C_options_side_effects.lua", "C_menu_files.lua", "C_ui_sound_calls.lua", "C_world_frame_order.lua", "C_world_pause.lua", "C_world_clock_events.lua", "C_world_boot_events.lua", "C_core_misc_api.lua", "C_audio_misc.lua"):
        if name not in ran:
            unobserved("probe " + name, "did not run")
        elif name in failed:
            rec("probe " + name, "FAIL", "raised a Lua error")

    width = max(len(r[0]) for r in results)
    counts = Counter(r[1] for r in results)
    for rule, st, msg, _ in results:
        print(f"{st:13s} {rule:{width}s}  {msg}")
    print("\n" + "  ".join(f"{k}={v}" for k, v in sorted(counts.items())))
    if json_out:
        with open(json_out, "w") as f:
            json.dump([{"rule": r, "status": s, "message": m, "ledger": l} for r, s, m, l in results], f, indent=1)
    return 0 if counts.get("FAIL", 0) == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
