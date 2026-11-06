#!/usr/bin/env python3
"""Headless oracle run: stock dedicated server + our probe mod -> JSON snapshots.

Usage: python3 tools/oracle/run.py [--scenario ID] [--samples N] [--every-ticks N] [--timeout S]
See tools/oracle/README.md. Standard library only.
"""
import argparse, hashlib, json, os, re, resource, shutil, signal, socket, subprocess, sys, time, tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
import resource_guard as guard  # noqa: E402  (server slots, memory guard, bounded readers, kill-by-pid; see its docstring)
MOD_SRC = ROOT / "tools" / "oracle_mod"
MOD_ID = "pzr_oracle"
SERVER_NAME = "pzr_oracle"
OUT_NAME = "pzr_oracle_out.txt"
CFG_NAME = "pzr_oracle_scenario.txt"
INI = """Mods={mods}
Map={map}
Open=true
UPnP=false
PauseEmpty=false
DefaultPort={port}
UDPPort={udp}
"""
FIELDS = {"scenario": str, "kind": str, "sample": int, "ticks": int, "ptick": int, "ms": int,
          "year": int, "month": int, "day": int, "hour": float}
# Log lines that mean the run is not trustworthy. Stock ERROR/WARN noise is only counted.
BAD_LOG = [re.compile(p) for p in (
    r"required mod .* not found", r"attempt to (index|call|perform|compare|concatenate)",
    r"LuaException|Exception in thread|OutOfMemoryError|StackOverflowError",
    r"(ERROR|WARN)\b.*(" + MOD_ID + r"|PzrOracle)", r"Lua.*(error in|stack trace)",
)]
LUAVM_BAD_LOG = [BAD_LOG[0], re.compile(r"OutOfMemoryError|StackOverflowError|Exception in thread")]


MAP_SCENARIOS = ("map_dump", "map_dump_basements", "map_basements")
# With the Java pathfinder (map scenarios) the server's quit handler still stops the native one, which was never
# started; the resulting exception comes after the scenario's end line and the save, and is not a run fault.
MAP_QUIT_NOISE = re.compile(r'Exception in thread "Thread-0".*PathfindNativeThread\.instance" is null')
# Scenarios whose lines (other than start and end) carry no clock fields.
# api_dump (names of the Lua-visible classes and global functions), api_signatures (the same classes with parameter lists, needs
# the reflection helpers that only work in debug mode, so the server starts with -Ddebug=true) and lua_globals (every Lua
# global after the shipped Lua has loaded, and the data-script callback names): see tools/oracle_mod PzrApiDump.lua.
API_SCENARIOS = ("api_dump", "api_signatures", "lua_globals", "lua_values")
DEBUG_SCENARIOS = ("api_signatures",)
NO_CLOCK = ("luavm", "items_dump", "items_dump_inst", "recipes_dump", "fluids_dump", "scripts_dump", "tiles_dump", *MAP_SCENARIOS, "world_region", "explore",
            *API_SCENARIOS)
ITEMS_SCENARIOS = ("items_dump", "items_dump_inst")
# world_region: a box of the map in the world snapshot format (docs/dev/tool-formats.md, section 3). It runs with the
# map_dump server arguments, sandbox and files; the box comes from --region.
REGION_SCENARIO = "world_region"
DEFAULT_REGION = "10688,10703,9376,9391,0,1"
REGION_KINDS = ("header", "square", "character", "footer")
# Extra server arguments a scenario always needs. map_dump: no procedural generation, foraging or attachment pass on
# newly loaded chunks (so squares hold what the map files place) and a fixed world seed.
MAP_ARGS = ["-no-worldgen", "-no-foraging", "-no-attachment", "-seed=pzr"]
SCENARIO_SERVER_ARGS = {"map_dump": MAP_ARGS, "map_dump_basements": MAP_ARGS, "map_basements": MAP_ARGS}
# Sandbox settings a scenario needs (written as <servername>_SandboxVars.lua; unnamed settings keep their defaults).
# map_dump: zombie intensity read as stored in the map files (no seeded noise multiplier).
SCENARIO_SANDBOX = {"map_dump": {"ZombieVoronoiNoise": "false"}, "map_dump_basements": {"ZombieVoronoiNoise": "false"},
                    "map_basements": {"ZombieVoronoiNoise": "false"}}
# Files a scenario puts into the scratch cache folder before the server starts.
# Both map scenarios: the Java pathfinder instead of the native one (the native one keeps a growing direct buffer per
# loaded chunk while no player is connected; 2 GB run out after about 120 chunks). map_dump: an empty basement
# placement file in the new save, so no basement or access stamp is placed (spec B9); map_dump_basements keeps them.
PATHFIND_JAVA = {"debug-options.ini": "version=1\nPathfind.UseNativeCode=false\n"}
NO_BASEMENTS = {"Saves/Multiplayer/" + SERVER_NAME + "/map_basements.bin": b"BSMT" + bytes.fromhex("000000fb" "00000001" "00000000" "00000000")}
SCENARIO_FILES = {"map_dump": {**PATHFIND_JAVA, **NO_BASEMENTS}, "map_dump_basements": PATHFIND_JAVA, "map_basements": PATHFIND_JAVA}


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def read_snapshots(path):
    """(rows, unparseable lines). Read as a stream with caps (resource_guard.read_snapshots_bounded): `rows.truncation`
    is None, or says that a line or the file was too big to read, which also counts as an unparseable line."""
    return guard.read_snapshots_bounded(path)


# Guards for probes that can make the server log without end (deep recursion logs a stack trace per overflow):
# the wait loop stops the server when server.log passes LOG_CAP_BYTES, and the log is read back as head and tail only.
LOG_CAP_BYTES = 256 * 1024 * 1024
LOG_READ_BYTES = 4 * 1024 * 1024


# Lines the validity checks look for. A long log is read as a stream: its head, its tail and every middle line that
# matches one of these are kept (resource_guard.digest_log), so no check loses a line it needs.
LOG_INTERESTING = [*BAD_LOG, MAP_QUIT_NOISE, re.compile(r"\*\*\* SERVER STARTED \*\*\*\*"), re.compile(r"version=(\S+)")]


def read_log_capped(path, each=LOG_READ_BYTES):
    """The first and last `each` bytes of a log as text (the whole log when it is smaller)."""
    size = path.stat().st_size
    with open(path, "rb") as f:
        if size <= 2 * each:
            return f.read().decode(errors="replace")
        head = f.read(each)
        f.seek(size - each)
        tail = f.read(each)
    return head.decode(errors="replace") + f"\n[... {size - 2 * each} bytes of log left out ...]\n" + tail.decode(errors="replace")


def lift_address_space_limit():
    """In the server child: undo the runner's RLIMIT_AS (set from PZR_RUNNER_AS_LIMIT_MB) so the JVM can map its heap."""
    try:
        _, hard = resource.getrlimit(resource.RLIMIT_AS)
        resource.setrlimit(resource.RLIMIT_AS, (hard, hard))
    except (ValueError, OSError):
        pass


def kill_now(proc):
    """End the server's process group by its pid without asking (the group id of a server started with start_new_session)."""
    try:
        os.killpg(proc.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    proc.wait(30)
    guard.forget_server(proc)
    return "sigkill-log-cap"


SAVE_DONE_MARKER = b"Saving finish"
FAST_STOP_WAIT_S = 10


def fast_stop(proc, log_path):
    """After the end line: send quit, wait until the server has logged that it finished saving, then end its process group
    by pid instead of waiting out the rest of its shutdown (about 5 s of idle wait in the pinned build). Returns the stop
    method, or None when the save marker did not show (the caller then uses the slow stop)."""
    try:
        proc.stdin.write(b"quit\n"); proc.stdin.flush()
    except OSError:
        pass
    deadline = time.time() + FAST_STOP_WAIT_S
    while time.time() < deadline and proc.poll() is None:
        with open(log_path, "rb") as f:
            f.seek(max(0, log_path.stat().st_size - 65536))
            if SAVE_DONE_MARKER in f.read():
                try:
                    os.killpg(proc.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                proc.wait(10)
                return "fast-stop"
        time.sleep(0.2)
    return None


def stop(proc, quit_wait=60):
    """Ask via the console, then SIGTERM, then SIGKILL. Returns how it ended."""
    guard.forget_server(proc)
    method = "already-exited"
    if proc.poll() is None:
        method = "quit"
        try:
            proc.stdin.write(b"quit\n"); proc.stdin.flush()
        except OSError:
            pass
        try:
            proc.wait(quit_wait)
        except subprocess.TimeoutExpired:
            method = "sigterm"
            os.killpg(proc.pid, signal.SIGTERM)
            try:
                proc.wait(30)
            except subprocess.TimeoutExpired:
                method = "sigkill"
                os.killpg(proc.pid, signal.SIGKILL)
                proc.wait(10)
    # start-server.sh runs java as a child; make sure nothing in the group survives.
    try:
        os.killpg(proc.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    return method


def check(name, ok, detail, results):
    results.append({"check": name, "ok": bool(ok), "detail": detail})


def validate(rows, bad_rows, log_text, lock, jar_hash, args):
    r = []
    kinds = [x.get("kind") for x in rows]
    ok = bool(rows) and kinds[0] == "start" and kinds[-1] == "end" and not bad_rows
    check("scenario_reached_last_step", ok,
          f"{len(rows)} lines, first={kinds[:1]}, last={kinds[-1:]}, unparseable={bad_rows}", r)
    check("scenario_id", bool(rows) and all(x.get("scenario") == args.scenario for x in rows),
          f"expected {args.scenario!r}", r)
    luavm = args.scenario in NO_CLOCK
    # In these scenarios the body lines carry no clock fields; only start and end do.
    clock = [x for x in rows if not luavm or x.get("kind") in ("start", "end")]
    miss = [(i, k) for i, x in enumerate(clock) for k, t in FIELDS.items()
            if not isinstance(x.get(k), (int, float) if t is float else t)]
    rng = [i for i, x in enumerate(clock) if not (0 <= x.get("month", -1) <= 11 and 0 <= x.get("day", -1) <= 30
                                                  and 0 <= x.get("hour", -1) < 24 and x.get("year", 0) > 0)]
    mono = all(b["ms"] >= a["ms"] and b["ptick"] >= a["ptick"] and (luavm or b["sample"] == a["sample"] + 1)
               for a, b in zip(clock, clock[1:]))
    check("required_fields", clock and not miss and not rng and mono,
          f"missing/typed wrong={miss[:3]} out_of_range={rng[:3]} monotonic={mono}", r)
    if args.scenario == "luavm":
        probes = [x for x in rows if x.get("kind") == "probe"]
        orders = [x for x in rows if x.get("kind") == "order"]
        end = rows[-1] if rows else {}
        good = (bool(probes) and end.get("probes") == len(probes) and end.get("order_entries") == len(orders)
                and [x.get("sample") for x in probes] == list(range(1, len(probes) + 1))
                and len({x.get("name") for x in probes}) == len(probes)
                and all(isinstance(x.get("name"), str) and isinstance(x.get("result"), str) for x in probes)
                and not any(x.get("kind") == "error" for x in rows))
        check("luavm_probes_complete", good,
              f"probes={len(probes)} order_entries={len(orders)} end_probes={end.get('probes')} "
              f"end_order_entries={end.get('order_entries')}", r)
    if args.scenario in ITEMS_SCENARIOS:
        check_items_dump(rows, r, args)
    if args.scenario == "recipes_dump":
        check_recipes_dump(rows, r)
    if args.scenario == "fluids_dump":
        check_fluids_dump(rows, r)
    if args.scenario == "scripts_dump":
        check_scripts_dump(rows, r)
    if args.scenario == "tiles_dump":
        check_tiles_dump(rows, r)
    if args.scenario in MAP_SCENARIOS:
        check_map_dump(rows, r)
    if args.scenario == REGION_SCENARIO:
        check_world_region(rows, r, args.region)
    if args.scenario in API_SCENARIOS:
        check_api_dump(rows, r, args.scenario)
    started = "*** SERVER STARTED ****" in log_text
    # Probes deliberately call require on missing names, which the game logs as a warning for the mod.
    # The game also logs every error a probe provokes (even inside pcall), so only fatal patterns apply there.
    bad_patterns = LUAVM_BAD_LOG if args.scenario in ("luavm", "explore", "recipes_dump", "fluids_dump", "scripts_dump", "tiles_dump", REGION_SCENARIO, *MAP_SCENARIOS, *ITEMS_SCENARIOS, *API_SCENARIOS) else BAD_LOG
    bad = [ln[:160] for ln in log_text.splitlines() if any(p.search(ln) for p in bad_patterns)
           and not ((args.scenario in (*MAP_SCENARIOS, REGION_SCENARIO, *API_SCENARIOS) or args.map_setup) and MAP_QUIT_NOISE.search(ln))]
    check("world_loaded_no_errors", started and not bad,
          f"server_started_marker={started} bad_log_lines={len(bad)} {bad[:2]}", r)
    ver = re.search(r"version=(\S+)", log_text)
    want = lock.get("game_version_constant", "?")
    check("build_matches_lock", jar_hash == lock["jar"]["sha256"] and bool(ver) and ver.group(1).startswith(want),
          f"jar_sha256_equal={jar_hash == lock['jar']['sha256']} log_version={ver and ver.group(1)} lock={want}", r)
    rate = measure_rate(rows)
    if args.tick_rate is None:
        check("tick_rate", True, f"not pinned by scenario (server cannot pin it); measured {rate}", r)
    else:
        check("tick_rate", rate["ptick_per_s"] is not None and
              abs(rate["ptick_per_s"] - args.tick_rate) <= 0.05 * args.tick_rate,
              f"scenario {args.tick_rate}, measured {rate}", r)
    return r, rate


ITEMS_MIN, ITEMS_MAX = 1000, 100000
ITEM_REQUIRED_PROPS = ("getFullName", "getName", "getModuleName", "getItemType", "getActualWeight", "getTags")


def items_dump_problems(rows):
    """Structural problems in an items_dump output; an empty list means the dump is well formed."""
    items = [x for x in rows if x.get("kind") == "item"]
    metas = [x for x in rows if x.get("kind") == "meta"]
    end = rows[-1] if rows else {}
    problems = []
    if len(metas) != 1:
        problems.append(f"{len(metas)} meta lines")
    elif not metas[0].get("readable") or metas[0].get("items") != len(items):
        problems.append("meta line empty or its item count differs from the item lines")
    if end.get("items") != len(items):
        problems.append(f"end line says {end.get('items')} items, {len(items)} lines present")
    if not ITEMS_MIN <= len(items) <= ITEMS_MAX:
        problems.append(f"item count {len(items)} outside {ITEMS_MIN}..{ITEMS_MAX}")
    fulls = [x.get("full") for x in items]
    if len(set(fulls)) != len(fulls):
        problems.append("duplicate full types")
    if fulls != sorted(fulls):
        problems.append("item lines not sorted by full type")
    if [x.get("sample") for x in items] != list(range(1, len(items) + 1)):
        problems.append("item sample numbers are not 1..N")
    for x in items:
        props = x.get("props")
        bad = (not isinstance(x.get("full"), str) or "." not in x["full"] or not isinstance(props, dict)
               or any(k not in props for k in ITEM_REQUIRED_PROPS)
               or props.get("getFullName") != "s:" + str(x.get("full"))
               or not isinstance(x.get("script"), list) or not x["script"]
               or not isinstance(x.get("bodies"), list) or len(x["bodies"]) % 2)
        if bad:
            problems.append(f"malformed item line for {x.get('full')!r}")
            break
    return problems


def previous_valid_run(golden, jar_hash, current_id):
    """The newest earlier valid run of the scenario for the same jar, or None."""
    for d in sorted((p for p in golden.glob("2*") if p.name != current_id), reverse=True):
        try:
            m = json.loads((d / "meta.json").read_text())
        except (OSError, ValueError):
            continue
        if m.get("valid") and m.get("jar_sha256") == jar_hash:
            return d
    return None


def check_items_dump(rows, results, args):
    problems = items_dump_problems(rows)
    items = [x for x in rows if x.get("kind") == "item"]
    check("items_dump_well_formed", not problems, f"items={len(items)} problems={problems[:3]}", results)
    broken = [x.get("full") for x in items if "part_error" in json.dumps(x)]
    check("items_dump_no_part_error", not broken, f"items with a failed part: {len(broken)} {broken[:3]}", results)
    errors = [x for x in rows if x.get("kind") == "error"]
    check("items_dump_no_lua_error", not errors, f"error lines={len(errors)} {[e.get('message') for e in errors[:1]]}",
          results)


RECIPES_MIN, RECIPES_MAX = 100, 100000
RECIPE_REQUIRED_PROPS = ("getName", "getInputs", "getOutputs", "getCategory", "getTags", "getTime")


def recipes_dump_problems(rows):
    """Structural problems in a recipes_dump output; an empty list means the dump is well formed."""
    recipes = [x for x in rows if x.get("kind") == "recipe"]
    items = [x for x in rows if x.get("kind") == "item"]
    metas = [x for x in rows if x.get("kind") == "meta"]
    end = rows[-1] if rows else {}
    problems = []
    if len(metas) != 1 or metas[0].get("recipes") != len(recipes) or metas[0].get("items") != len(items):
        problems.append("meta line missing or its counts differ from the recipe and item lines")
    if end.get("recipes") != len(recipes) or end.get("items") != len(items):
        problems.append(f"end line says {end.get('recipes')} recipes and {end.get('items')} items")
    if not RECIPES_MIN <= len(recipes) <= RECIPES_MAX or not ITEMS_MIN <= len(items) <= ITEMS_MAX:
        problems.append(f"recipe count {len(recipes)} or item count {len(items)} out of range")
    keys = [(x.get("full"), x.get("source"), x.get("order")) for x in recipes]
    if keys != sorted(keys) or len({k[:2] for k in keys}) != len(keys):
        problems.append("recipe lines not sorted by full name and source, or a full name repeats within a source")
    for source in ("craftRecipe", "entity"):
        orders = sorted(x.get("order") for x in recipes if x.get("source") == source)
        if orders != list(range(1, len(orders) + 1)):
            problems.append(f"{source} order numbers are not 1..N")
    fulls = [x.get("full") for x in items]
    if fulls != sorted(set(fulls)):
        problems.append("item lines not sorted or not unique")
    for kind, lines in (("recipe", recipes), ("item", items)):
        if [x.get("sample") for x in lines] != list(range(1, len(lines) + 1)):
            problems.append(f"{kind} sample numbers are not 1..N")
    bad = [x.get("name") for x in recipes if not isinstance(x.get("props"), dict)
           or any(k not in x["props"] for k in RECIPE_REQUIRED_PROPS)
           or x["props"].get("getName") != "s:" + str(x.get("name"))]
    if bad:
        problems.append(f"malformed recipe lines: {bad[:3]}")
    if any(not isinstance(x.get("props"), dict) or "isUsedInRecipes" not in x["props"] for x in items):
        problems.append("item line without the derived values")
    return problems


def check_recipes_dump(rows, results):
    problems = recipes_dump_problems(rows)
    check("recipes_dump_well_formed", not problems, f"problems={problems[:3]}", results)
    broken = [x.get("name") or x.get("full") for x in rows if x.get("kind") in ("recipe", "item")
              and ("part_error" in json.dumps(x) or '"e:' in json.dumps(x))]
    check("recipes_dump_no_failed_read", not broken, f"lines with a failed read: {len(broken)} {broken[:3]}", results)
    errors = [x for x in rows if x.get("kind") == "error"]
    check("recipes_dump_no_lua_error", not errors, f"error lines={len(errors)} {[e.get('message') for e in errors[:1]]}",
          results)


FLUID_KINDS = ("fluid_script", "fluid", "energy_script")


def fluids_dump_problems(rows):
    """Structural problems in a fluids_dump output; an empty list means the dump is well formed."""
    metas = [x for x in rows if x.get("kind") == "meta"]
    end = rows[-1] if rows else {}
    problems = []
    counts = {k: [x for x in rows if x.get("kind") == k] for k in FLUID_KINDS}
    want = {"fluid_script": "fluid_scripts", "fluid": "fluids", "energy_script": "energy_scripts"}
    if len(metas) != 1 or any(metas[0].get(want[k]) != len(v) or end.get(want[k]) != len(v) for k, v in counts.items()):
        problems.append("meta or end line counts differ from the lines")
    if not counts["fluid_script"] or not counts["fluid"] or not counts["energy_script"]:
        problems.append("a kind of line is missing (fluid list or energy list not readable?)")
    for kind, lines in counts.items():
        names = [x.get("name") for x in lines]
        if names != sorted(set(names)) or [x.get("sample") for x in lines] != list(range(1, len(lines) + 1)):
            problems.append(f"{kind} lines not sorted, unique and numbered")
        if sorted(x.get("order") for x in lines) != list(range(1, len(lines) + 1)):
            problems.append(f"{kind} order numbers are not 1..N")
        if any(not isinstance(x.get("props"), dict) or not x["props"] for x in lines):
            problems.append(f"{kind} line without values")
    return problems


def check_fluids_dump(rows, results):
    problems = fluids_dump_problems(rows)
    check("fluids_dump_well_formed", not problems, f"problems={problems[:3]}", results)
    broken = [x.get("name") for x in rows if x.get("kind") in FLUID_KINDS
              and ("part_error" in json.dumps(x) or '"e:' in json.dumps(x))]
    check("fluids_dump_no_failed_read", not broken, f"lines with a failed read: {len(broken)} {broken[:3]}", results)
    errors = [x for x in rows if x.get("kind") == "error"]
    check("fluids_dump_no_lua_error", not errors, f"error lines={len(errors)}", results)


def scripts_dump_kinds(rows):
    """Script kinds that have lines in a scripts_dump output, in the order of the meta line's counts."""
    metas = [x for x in rows if x.get("kind") == "meta"]
    return list(metas[0].get("counts", {})) if metas else []


def scripts_dump_problems(rows):
    """Structural problems in a scripts_dump output; an empty list means the dump is well formed."""
    metas = [x for x in rows if x.get("kind") == "meta"]
    end = rows[-1] if rows else {}
    problems = []
    if len(metas) != 1 or not metas[0].get("counts") or end.get("counts") != metas[0].get("counts"):
        return ["meta line missing or end counts differ from the meta counts"]
    for kind, count in metas[0]["counts"].items():
        lines = [x for x in rows if x.get("kind") == kind]
        if len(lines) != count or count == 0:
            problems.append(f"{kind}: {len(lines)} lines, meta says {count}")
            continue
        names = [x.get("name") for x in lines]
        if names != sorted(set(names)) or [x.get("sample") for x in lines] != list(range(1, len(lines) + 1)):
            problems.append(f"{kind} lines not sorted, unique and numbered")
        if sorted(x.get("order") for x in lines) != list(range(1, len(lines) + 1)):
            problems.append(f"{kind} order numbers are not 1..N")
        if any(not isinstance(x.get("props"), dict) or not x["props"] for x in lines):
            problems.append(f"{kind} line without values")
    return problems


def check_scripts_dump(rows, results):
    problems = scripts_dump_problems(rows)
    check("scripts_dump_well_formed", not problems, f"problems={problems[:3]}", results)
    kinds = scripts_dump_kinds(rows)
    broken = [x.get("name") for x in rows if x.get("kind") in kinds
              and ("part_error" in json.dumps(x) or '"e:' in json.dumps(x))]
    check("scripts_dump_no_failed_read", not broken, f"lines with a failed read: {len(broken)} {broken[:3]}", results)
    errors = [x for x in rows if x.get("kind") == "error"]
    check("scripts_dump_no_lua_error", not errors, f"error lines={len(errors)} {[e.get('message') for e in errors[:1]]}",
          results)


SPRITES_MIN, SPRITES_MAX = 10000, 2000000
SPRITE_REQUIRED_FIELDS = ("name", "id", "values", "props", "flags")


def tiles_dump_problems(rows):
    """Structural problems in a tiles_dump output; an empty list means the dump is well formed."""
    sprites = [x for x in rows if x.get("kind") == "sprite"]
    metas = [x for x in rows if x.get("kind") == "meta"]
    end = rows[-1] if rows else {}
    problems = []
    if len(metas) != 1 or metas[0].get("sprites") != len(sprites) or metas[0].get("map_size") != len(sprites):
        problems.append("meta line missing or its counts differ from the sprite lines")
    if end.get("sprites") != len(sprites):
        problems.append(f"end line says {end.get('sprites')} sprites")
    if not SPRITES_MIN <= len(sprites) <= SPRITES_MAX:
        problems.append(f"sprite count {len(sprites)} out of range")
    names = [x.get("name") for x in sprites]
    if names != sorted(set(names)) or [x.get("sample") for x in sprites] != list(range(1, len(sprites) + 1)):
        problems.append("sprite lines not sorted, unique and numbered")
    if metas and (not isinstance(metas[0].get("flag_types"), list) or not isinstance(metas[0].get("object_types"), list)):
        problems.append("meta line without the flag and object type lists")
    bad = [x.get("name") for x in sprites if any(k not in x for k in SPRITE_REQUIRED_FIELDS)
           or not isinstance(x.get("props"), list) or not isinstance(x.get("flags"), list)]
    if bad:
        problems.append(f"malformed sprite lines: {bad[:3]}")
    return problems


def check_tiles_dump(rows, results):
    problems = tiles_dump_problems(rows)
    check("tiles_dump_well_formed", not problems, f"problems={problems[:3]}", results)
    # getSheetGridIdFromName fails by design on names whose last part is not a number; that is a measured value.
    broken = [x.get("name") for x in rows if x.get("kind") == "sprite"
              and '"e:' in json.dumps({k: v for k, v in x.items() if k != "values"})]
    check("tiles_dump_no_failed_read", not broken, f"lines with a failed read: {len(broken)} {broken[:3]}", results)
    errors = [x for x in rows if x.get("kind") == "error"]
    check("tiles_dump_no_lua_error", not errors, f"error lines={len(errors)} {[e.get('message') for e in errors[:1]]}",
          results)


MAP_KINDS = ("cell", "building", "room", "chunk", "square")

# Body line kinds of the API scenarios (the end line carries the counts the lines must add up to).
API_KINDS = {"api_dump": ("class", "classtable", "global_function", "event"),
             "api_signatures": ("signatures", "signature_error", "no_instance"),
             "lua_globals": ("global", "callback", "nonstring_key"),
             "lua_values": ("constant", "shape", "probe", "event_fired")}
# Counts a valid run has at least (the pinned build measured 1,044 classes, 850 global functions; a dump far below is broken).
API_MINIMUMS = {"api_dump": {"class": 1000, "global_function": 800, "event": 200},
                "api_signatures": {"signatures": 300}, "lua_globals": {"global": 2000},
                "lua_values": {"constant": 5000, "probe": 10}}


def api_dump_problems(rows, scenario):
    """Structural problems in an API scenario output; an empty list means the dump is well formed."""
    end = rows[-1] if rows else {}
    kinds = API_KINDS[scenario]
    body = [x for x in rows if x.get("kind") in kinds]
    count = lambda k: sum(1 for x in body if x.get("kind") == k)  # noqa: E731
    problems = []
    if any(x.get("kind") == "error" for x in rows) or end.get("failed"):
        problems.append("Lua error line or failed end line")
    for kind, least in API_MINIMUMS[scenario].items():
        if count(kind) < least:
            problems.append(f"{kind} lines {count(kind)} < {least}")
    if scenario == "api_dump":
        if end.get("classes") != count("class") or end.get("global_functions") != count("global_function") or end.get("events") != count("event"):
            problems.append("end counts differ from the lines")
        if end.get("class_tables", 0) + end.get("nested_class_tables", 0) != count("classtable"):
            problems.append("class table counts differ from the lines")
        keys = [x.get("class") for x in body if x.get("kind") == "class"]
        if keys != sorted(keys) or len(set(keys)) != len(keys):
            problems.append("class lines not sorted and unique")
    if scenario == "api_signatures":
        if end.get("with_instance") != count("signatures") or end.get("without_instance") != count("no_instance"):
            problems.append("end counts differ from the lines")
        if end.get("classes") != end.get("with_instance", 0) + end.get("without_instance", 0):
            problems.append("classes != with + without instance")
        if any(x.get("n_methods") != len(x.get("methods", [])) for x in body if x.get("kind") == "signatures"):
            problems.append("a signatures line has a method count that differs from its list")
    if scenario == "lua_globals":
        names = [x.get("name") for x in body if x.get("kind") == "global"]
        if names != sorted(names) or len(set(names)) != len(names):
            problems.append("global lines not sorted and unique")
        if end.get("globals") != len(names):
            problems.append("end count differs from the global lines")
        if end.get("callbacks") != count("callback"):
            problems.append("callback count differs from the lines")
    return problems


def check_api_dump(rows, results, scenario):
    problems = api_dump_problems(rows, scenario)
    check(f"{scenario}_well_formed", not problems, f"problems={problems[:3]}", results)


def map_dump_problems(rows):
    """Structural problems in a map_dump output; an empty list means the dump is well formed."""
    metas = [x for x in rows if x.get("kind") == "meta"]
    end = rows[-1] if rows else {}
    lines = {k: [x for x in rows if x.get("kind") == k] for k in MAP_KINDS}
    want = {"cell": "cells", "building": "buildings", "room": "rooms", "chunk": "chunks", "square": "squares"}
    problems = []
    if len(metas) != 1 or metas[0].get("cells") != len(lines["cell"]) or metas[0].get("buildings") != len(lines["building"]):
        problems.append("meta line missing or its counts differ from the cell and building lines")
    if any(end.get(want[k]) != len(v) for k, v in lines.items()):
        problems.append("end line counts differ from the lines")
    for k, v in lines.items():
        if [x.get("sample") for x in v] != list(range(1, len(v) + 1)):
            problems.append(f"{k} sample numbers are not 1..N")
    if not lines["cell"] or not lines["building"] or not lines["room"] or not lines["square"]:
        problems.append("a kind of line is missing")
    if any(not x.get("loaded") for x in lines["chunk"]):
        problems.append(f"{sum(not x.get('loaded') for x in lines['chunk'])} sampled chunks failed to load")
    keys = [(x.get("x"), x.get("y"), x.get("z")) for x in lines["square"]]
    if len(set(keys)) != len(keys):
        problems.append("a square repeats")
    ids = [x.get("id") for x in lines["building"]]
    if len(set(ids)) != len(ids) or "?" in ids:
        problems.append("building ids repeat or are unreadable")
    return problems


def world_region_problems(rows, region):
    """Structural problems in a world_region output; an empty list means the snapshot is well formed."""
    headers = [x for x in rows if x.get("kind") == "header"]
    footers = [x for x in rows if x.get("kind") == "footer"]
    squares = [x for x in rows if x.get("kind") == "square"]
    chars = [x for x in rows if x.get("kind") == "character"]
    x0, x1, y0, y1, z0, z1 = (int(v) for v in region.split(","))
    problems = []
    if len(headers) != 1 or headers[0].get("format") != "pzr-world-snapshot/1" or len(footers) != 1:
        problems.append("header or footer missing, or the format is not pzr-world-snapshot/1")
    if headers and headers[0].get("region") != {"x": [x0, x1], "y": [y0, y1], "z": [z0, z1]}:
        problems.append("header region differs from the requested one")
    if footers and (footers[0].get("squares") != len(squares) or footers[0].get("characters") != len(chars)):
        problems.append("footer counts differ from the lines")
    if footers and footers[0].get("chunk_errors"):
        problems.append(f"{footers[0]['chunk_errors']} chunks failed to load")
    keys = [(x.get("z"), x.get("y"), x.get("x")) for x in squares]
    if keys != sorted(keys) or len(set(keys)) != len(keys):
        problems.append("square lines are not sorted by z, y, x or a square repeats")
    if any(not (x0 <= x.get("x", x0 - 1) <= x1 and y0 <= x.get("y", y0 - 1) <= y1 and z0 <= x.get("z", z0 - 1) <= z1) for x in squares):
        problems.append("a square lies outside the region")
    if not squares:
        problems.append("no square lines")
    return problems


def check_world_region(rows, results, region):
    problems = world_region_problems(rows, region)
    check("world_region_well_formed", not problems, f"problems={problems[:3]}", results)
    errors = [x for x in rows if x.get("kind") == "error"]
    check("world_region_no_lua_error", not errors, f"error lines={len(errors)} {[e.get('message') for e in errors[:1]]}",
          results)


def check_map_dump(rows, results):
    problems = map_dump_problems(rows)
    check("map_dump_well_formed", not problems, f"problems={problems[:3]}", results)
    errors = [x for x in rows if x.get("kind") == "error"]
    check("map_dump_no_lua_error", not errors, f"error lines={len(errors)} {[e.get('message') for e in errors[:1]]}",
          results)


def check_body_repeat(rows, previous, results, kinds, label):
    """Same jar: identical body lines (of the given kinds) as the previous valid run."""
    prev_rows, _ = read_snapshots(previous / "snapshots.jsonl")
    body = lambda rs: [x for x in rs if x.get("kind") in kinds]  # noqa: E731
    now, before = body(rows), body(prev_rows)
    differing = [i for i, (a, b) in enumerate(zip(now, before)) if a != b]
    check(f"{label}_identical_to_previous_run", len(now) == len(before) and not differing,
          f"previous={previous.name} lines now={len(now)} before={len(before)} differing={len(differing)}", results)


def check_recipes_dump_repeat(rows, previous, results):
    """Same jar: identical recipe and item lines as the previous valid run."""
    prev_rows, _ = read_snapshots(previous / "snapshots.jsonl")
    body = lambda rs: [x for x in rs if x.get("kind") in ("recipe", "item")]  # noqa: E731
    now, before = body(rows), body(prev_rows)
    differing = [i for i, (a, b) in enumerate(zip(now, before)) if a != b]
    check("recipes_dump_identical_to_previous_run", len(now) == len(before) and not differing,
          f"previous={previous.name} lines now={len(now)} before={len(before)} differing={len(differing)}", results)


def comparable_items(rows):
    """Item lines without the machine-specific install path, keyed by full type."""
    out = {}
    for x in rows:
        if x.get("kind") == "item":
            y = json.loads(json.dumps(x))
            y.get("props", {}).pop("getFileAbsPath", None)
            out[x["full"]] = y
    return out


def check_items_dump_repeat(rows, previous, results, exact):
    """Same jar: same item list as the previous valid run and, for the reproducible scenario, identical lines."""
    prev_rows, _ = read_snapshots(previous / "snapshots.jsonl")
    now, before = comparable_items(rows), comparable_items(prev_rows)
    check("items_dump_same_items_as_previous_run", list(now) == list(before),
          f"previous={previous.name} now={len(now)} before={len(before)}", results)
    if exact:
        differing = [k for k in now if now[k] != before.get(k)]
        check("items_dump_identical_to_previous_run", not differing,
              f"{len(differing)} items differ, first {differing[:3]}", results)


def measure_rate(rows):
    """Updates per wall second between the first periodic sample and the end sample."""
    body = [x for x in rows if x.get("kind") in ("tick", "end") and "ms" in x and "ptick" in x]
    out = {"ptick_per_s": None, "tick_per_s": None, "game_hours_per_wall_s": None, "window_s": None}
    if len(body) >= 2 and body[-1]["ms"] > body[0]["ms"]:
        a, b = body[0], body[-1]
        s = (b["ms"] - a["ms"]) / 1000.0
        out.update(window_s=s, ptick_per_s=round((b["ptick"] - a["ptick"]) / s, 3))
        if "ticks" in a:
            out["tick_per_s"] = round((b["ticks"] - a["ticks"]) / s, 3)
        if "hour" in a:
            out["game_hours_per_wall_s"] = round((b["hour"] - a["hour"]) / s, 5)
    return out


NAMES_NAME = "pzr_names.txt"
CANDIDATE_PATTERNS = (("table", r"\btable\s+([A-Za-z0-9_]+)"), ("anim", r"\banim\s+([A-Za-z0-9_]+)"),
                      ("ragdoll", r"^\s*ragdoll\s+(\S+)"), ("hitreaction", r"^\s*physicsHitReaction\s+(\S+)"))


def vehicle_name_candidates(inst, extra_mods):
    """Names that vehicle part tables, animations and Lua function keys can have, as lines "<kind> <name>": every
    word after `table` and `anim` and every key inside a `lua { }` block in the scripts of the install and of the
    scratch mods. The scenario asks the game for each of these names; the values come from the game, only the
    names to ask for come from the text (a name that is not used simply reads as absent)."""
    roots = [inst / "media" / "scripts"]
    for mod in extra_mods:
        roots += [mod / "42" / "media" / "scripts", mod / "common" / "media" / "scripts"]
    found = {kind: set() for kind, _ in CANDIDATE_PATTERNS}
    found["func"] = set()
    found["timeline"] = set()
    for root in roots:
        for path in root.rglob("*.txt"):
            text = path.read_text(errors="replace")
            for kind, pattern in CANDIDATE_PATTERNS:
                found[kind].update(re.findall(pattern, text, re.M))
            for block in re.findall(r"\bsoundTimeline\s+[^{]*\{([^{}]*)\}", text):
                found["timeline"].update(k.strip() for k in re.findall(r"([^=,\s]+)\s*=", block))
            for block in re.findall(r"\blua\s*\{([^{}]*)\}", text):
                found["func"].update(re.findall(r"([A-Za-z0-9_]+)\s*=", block))
    return "".join(f"{kind} {name}\n" for kind in sorted(found) for name in sorted(found[kind]))


CALLBACKS_NAME = "pzr_callbacks.txt"
# Script fields whose value names a Lua function: the key, then a dotted name (or a quoted one), alone on the line or
# followed by a comma. Lines of the form `OnCreate = Recipe.OnCreate.Foo,` in item, recipe and entity scripts.
CALLBACK_LINE = re.compile(r"^\s*(On[A-Za-z]+|[A-Za-z]*Lua[A-Za-z]*|[A-Za-z]*Function[A-Za-z]*)\s*[=:]\s*\"?([A-Za-z_][\w.]*)\"?\s*[,;]?\s*$")


def callback_candidates(inst):
    """Lines "<field> <name>" for every script line of the install's media/scripts that names a Lua function in an
    `On...` field (the scenario asks the game whether each name resolves to a function; the names come from the text)."""
    found = set()
    for path in (inst / "media" / "scripts").rglob("*.txt"):
        for line in path.read_text(errors="replace").splitlines():
            m = CALLBACK_LINE.match(line)
            if m and m.group(1).startswith("On"):
                found.add((m.group(1), m.group(2)))
    return "".join(f"{key} {name}\n" for key, name in sorted(found))


def one_run(args, cfg, lock, jar_hash):
    """One server run behind the machine-wide server slot and memory guard (resource_guard); meta["resources"] says what
    it waited for and what it used."""
    with guard.ServerSlot(role="run.py", label=args.scenario) as slot:
        if DOG:
            DOG.set_deadline(getattr(args, 'hard_timeout', None) or args.timeout + HARD_TIMEOUT_EXTRA_S)
        meta, rows, cache = _one_run(args, cfg, lock, jar_hash)
    meta["resources"]["guard"] = slot.info
    return meta, rows, cache


DOG = None                       # the runner's watchdog thread (main sets it)
HARD_TIMEOUT_EXTRA_S = 240       # the whole run, quit and checks included, may take --timeout plus this


def server_java_pid(proc):
    """The java process under the start script (the script runs it as a child), or None."""
    table = guard.process_table()
    for pid in guard.descendants(table, proc.pid):
        if table[pid]["comm"] == "java":
            return pid
    return None


def server_memory_mb(pid):
    """(peak, current) resident MB of a process from /proc/<pid>/status, or (None, None)."""
    try:
        text = Path(f"/proc/{pid}/status").read_text()
        peak = int(re.search(r"VmHWM:\s+(\d+) kB", text).group(1)) // 1024
        now = int(re.search(r"VmRSS:\s+(\d+) kB", text).group(1)) // 1024
        return peak, now
    except (OSError, AttributeError, ValueError):
        return None, None


def _one_run(args, cfg, lock, jar_hash):
    setup = "map_dump" if args.map_setup or args.scenario == REGION_SCENARIO or args.scenario in API_SCENARIOS else args.scenario
    run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    cache = Path(cfg["scratch"]["runs"]) / run_id
    inst = Path(cfg["install"]["oracle"])
    for d in ("Server", "Lua", f"mods/{MOD_ID}/common/media", f"mods/{MOD_ID}/42/media"):
        (cache / d).mkdir(parents=True)
    for d in ("AnimSets", "actiongroups"):  # the game probes these in every mod dir
        (cache / f"mods/{MOD_ID}/common/media/{d}").mkdir()
        (cache / f"mods/{MOD_ID}/42/media/{d}").mkdir()
    shutil.copytree(MOD_SRC, cache / f"mods/{MOD_ID}/42", dirs_exist_ok=True,
                    ignore=shutil.ignore_patterns("client_mods"))
    for extra in args.extra_mod:  # scratch mods (script experiments), copied under mods/<dirname>/
        shutil.copytree(extra, cache / "mods" / extra.name)
    if args.probe_lua:
        shutil.copy(args.probe_lua, cache / "Lua" / "pzr_probe.lua")
    if args.scenario in ("scripts_dump", "explore"):
        (cache / "Lua" / NAMES_NAME).write_text(vehicle_name_candidates(inst, args.extra_mod))
    if args.scenario == "lua_globals":
        (cache / "Lua" / CALLBACKS_NAME).write_text(callback_candidates(inst))
    (cache / "Lua" / CFG_NAME).write_text(
        f"id={args.scenario}\nevery_ticks={args.every_ticks}\nsamples={args.samples}\n"
        + (f"region={args.region}\n" if args.scenario == REGION_SCENARIO else ""))
    files = dict(SCENARIO_FILES.get(setup, {}))
    if args.keep_basements:  # explore with --map-setup: let the world draw its own basement placement
        files.pop(next(iter(NO_BASEMENTS)), None)
    if args.basements_file:
        files[next(iter(NO_BASEMENTS))] = args.basements_file.read_bytes()
    for rel, content in files.items():
        target = cache / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        if isinstance(content, bytes):
            target.write_bytes(content)
        else:
            target.write_text(content)
    sandbox = dict(SCENARIO_SANDBOX.get(setup) or {})
    for assignment in args.sandbox:  # --sandbox Name=value overrides the scenario's sandbox setting
        key, _, value = assignment.partition("=")
        sandbox[key] = value
    if sandbox:
        (cache / "Server" / f"{SERVER_NAME}_SandboxVars.lua").write_text(
            "SandboxVars = {\n" + "".join(f"    {k} = {v},\n" for k, v in sandbox.items()) + "}\n")
    ini_text = INI.format(mods=";".join([MOD_ID] + [m.name for m in args.extra_mod]), map=args.map, port=args.port, udp=args.port + 1)
    (cache / "Server" / f"{SERVER_NAME}.ini").write_text(ini_text + "".join(f"{line}\n" for line in args.server_ini))
    scenario_args = SCENARIO_SERVER_ARGS.get(setup, [])
    if args.seed:  # --seed replaces the scenario's fixed world seed
        scenario_args = [a for a in scenario_args if not a.startswith("-seed=")] + [f"-seed={args.seed}"]
    heap_flags = getattr(args, "jvm_flags", None) or guard.JVM_PROFILES.get(getattr(args, "jvm_profile", "stock"))
    script = guard.server_script(inst, cache, heap_flags) if heap_flags and heap_flags != guard.STOCK_HEAP_FLAGS else inst / "start-server.sh"
    argv = ["bash", str(script), f"-cachedir={cache}", "-servername", SERVER_NAME,
            "-adminpassword", "pzr-oracle", "-nosteam"] + scenario_args + args.server_arg
    for p in (args.port, args.port + 1):
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
            try:
                s.bind(("0.0.0.0", p))
            except OSError as e:
                raise SystemExit(f"UDP port {p} busy: {e}")
    log = open(cache / "server.log", "wb")
    t0 = time.time()
    env = dict(os.environ)
    if args.scenario in DEBUG_SCENARIOS:  # the reflection helpers answer only in debug mode
        env["JAVA_TOOL_OPTIONS"] = (env.get("JAVA_TOOL_OPTIONS", "") + " -Ddebug=true").strip()
    elif args.scenario in API_SCENARIOS:  # names must not depend on a debug flag the caller left in the environment
        env.pop("JAVA_TOOL_OPTIONS", None)
    proc = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=log, stderr=subprocess.STDOUT,
                            start_new_session=True, env=env, preexec_fn=lift_address_space_limit)
    guard.register_server(proc)
    out = cache / "Lua" / OUT_NAME
    reason = "timeout"
    first_line_s = None
    tail = guard.SnapshotTail(out)       # reads only the bytes that are new since the last look
    java_pid, java_peak_mb = None, None
    while time.time() - t0 < args.timeout:
        time.sleep(1)
        tail.poll()
        if tail.last_row is not None and first_line_s is None:
            first_line_s = round(time.time() - t0, 1)
        if java_pid is None and proc.poll() is None:
            java_pid = server_java_pid(proc)
        if tail.last_row is not None and tail.last_row.get("kind") == "end":
            reason = "end-marker"; break
        if proc.poll() is not None:
            reason = f"server-exited({proc.returncode})"; break
        if (cache / "server.log").stat().st_size > LOG_CAP_BYTES:
            reason = "log-cap"; break
    t_end = time.time()
    if java_pid:
        java_peak_mb, _ = server_memory_mb(java_pid)
    if reason == "log-cap":  # a runaway log grows by 100 MB a second: end the server now, a quit would only add to it
        method = kill_now(proc)
    else:
        method = (fast_stop(proc, cache / "server.log") if getattr(args, "fast_stop", False) and reason == "end-marker" else None) or stop(proc)
    t1 = time.time()
    log.close()
    rows, bad_rows = read_snapshots(out)
    digest = guard.digest_log(cache / "server.log", LOG_INTERESTING)
    log_text = digest.text
    results, rate = validate(rows, bad_rows, log_text, lock, jar_hash, args)
    if rows.truncation:  # a cut file must not pass: the part that was not read may hold what a check needs
        check("snapshots_complete", False, f"snapshot file was cut while reading: {rows.truncation}", results)
    frames = [digest.last_frame] if digest.last_frame is not None else []
    stock_err = digest.error_lines
    meta = {
        "run_id": run_id, "scenario": args.scenario, "cachedir": str(cache),
        "build_id": lock["steam_build_id"], "game_version": lock["game_version_constant"],
        "jar_sha256": jar_hash, "samples": args.samples, "every_ticks": args.every_ticks,
        "server_args": argv[2:], "port": args.port, "region": args.region if args.scenario == REGION_SCENARIO else None,
        "wall_s": {"to_first_line": first_line_s, "to_end": round(t_end - t0, 1), "total": round(t1 - t0, 1)},
        "wait_result": reason, "stop_method": method, "exit_status": proc.returncode,
        "measured_rate": rate, "log_last_frame": int(frames[-1]) if frames else None,
        "stock_error_lines": stock_err, "checks": results,
        "resources": {"server_peak_rss_mb": java_peak_mb, "runner_peak_rss_mb": round(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024),
                      "server_phases_s": guard.log_phases(digest.text), "snapshots_truncated": rows.truncation,
                      "log": digest.info(), "load_avg_at_end": [round(x, 1) for x in os.getloadavg()]},
        "valid": all(c["ok"] for c in results),
        "started_utc": datetime.fromtimestamp(t0, timezone.utc).isoformat(),
    }
    return meta, rows, cache


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--scenario", default="smoke")
    ap.add_argument("--samples", type=int, default=6, help="periodic samples before the end marker")
    ap.add_argument("--every-ticks", type=int, default=300, help="server updates between samples")
    ap.add_argument("--timeout", type=int, default=180, help="seconds to wait for the end marker")
    ap.add_argument("--port", type=int, default=16261, help="UDP game port; port+1 is also used")
    ap.add_argument("--tick-rate", type=float, default=None, help="scenario-pinned updates/s to check against")
    ap.add_argument("--retry-once", action="store_true", help="repeat one failed run once, keeping both records")
    ap.add_argument("--probe-lua", type=Path, default=None, help="scenario explore: Lua file the mod runs")
    ap.add_argument("--extra-mod", type=Path, action="append", default=[],
                    help="extra mod directory (its folder name is the mod id) to load next to the probe mod")
    ap.add_argument("--server-arg", action="append", default=[],
                    help="extra argument for the server command line (repeatable), e.g. --server-arg=-no-worldgen")
    ap.add_argument("--map", default="Muldraugh, KY", help="the server's Map setting (folder or ;-separated list)")
    ap.add_argument("--map-setup", action="store_true",
                    help="use the map_dump server arguments, sandbox and files for this scenario (map experiments)")
    ap.add_argument("--region", default=DEFAULT_REGION, metavar="X0,X1,Y0,Y1,Z0,Z1",
                    help="scenario world_region: the box to dump, inclusive (at most 100 chunks)")
    ap.add_argument("--sandbox", action="append", default=[], metavar="Name=value",
                    help="sandbox setting written into the server's sandbox file (repeatable; overrides the scenario's)")
    ap.add_argument("--server-ini", action="append", default=[], metavar="Key=value",
                    help="extra line for the server's ini file (repeatable), for example SpawnPoint=10700,9400,0")
    ap.add_argument("--seed", default=None, help="the world seed text (replaces the scenario's fixed seed)")
    ap.add_argument("--keep-basements", action="store_true",
                    help="with --map-setup: do not write the empty basement placement file (the world draws its own)")
    ap.add_argument("--save-file", action="append", default=[], metavar="NAME",
                    help="copy this file of the run's save folder (for example map_basements.bin, map_worldgen.bin) into the golden folder")
    ap.add_argument("--basements-file", type=Path, default=None, metavar="PATH",
                    help="put this file in the new save as map_basements.bin (a world that already has its placement)")
    ap.add_argument("--keep-scratch", action="store_true")
    ap.add_argument("--max-runner-mb", type=int, default=None, metavar="MB",
                    help="end the run (server killed by pid) when this runner process passes this resident size (default 4096; 0 = off)")
    ap.add_argument("--hard-timeout", type=int, default=None, metavar="S",
                    help="end the run (server killed by pid) after S seconds in all, default --timeout + 240")
    ap.add_argument("--fast-stop", action="store_true",
                    help="after the end line, end the server as soon as it has saved instead of waiting out its shutdown (saves about 5 s)")
    ap.add_argument("--jvm-profile", default="stock", choices=sorted(guard.JVM_PROFILES),
                    help="JVM heap and collector flags: stock (the install's own, 2 GB heap, ZGC) or a measured lighter profile")
    ap.add_argument("--jvm-flags", default=None, metavar="FLAGS", help="replace the heap and collector flags (experiments), for example '-Xms512m -Xmx1g -XX:+UseSerialGC'")
    ap.add_argument("--no-guard", action="store_true", help="skip the server slot, the memory wait and the watchdog (PZR_ORACLE_GUARD=off)")
    args = ap.parse_args()
    if args.no_guard:
        os.environ["PZR_ORACLE_GUARD"] = "off"
    global DOG
    DOG = guard.start_watchdog(runner_mb=args.max_runner_mb)
    limit_mb = int(os.environ.get("PZR_RUNNER_AS_LIMIT_MB", "0") or 0)
    if limit_mb:  # memory cap for this runner process only (the server child lifts it)
        _, hard = resource.getrlimit(resource.RLIMIT_AS)
        resource.setrlimit(resource.RLIMIT_AS, (limit_mb * 1024 * 1024, hard))

    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    lock = json.loads((ROOT / "research-lock.json").read_text())
    jar_hash = sha256(Path(cfg["install"]["oracle"]) / "projectzomboid.jar")
    golden = Path(cfg["scratch"]["golden"]) / args.scenario

    final = None
    for attempt in range(2 if args.retry_once else 1):
        meta, rows, cache = one_run(args, cfg, lock, jar_hash)
        meta["attempt"] = attempt + 1
        if args.scenario == "recipes_dump":
            prev = previous_valid_run(golden, jar_hash, meta["run_id"])
            if prev:
                check_recipes_dump_repeat(rows, prev, meta["checks"])
                meta["valid"] = all(c["ok"] for c in meta["checks"])
        if args.scenario == "fluids_dump":
            prev = previous_valid_run(golden, jar_hash, meta["run_id"])
            if prev:
                check_body_repeat(rows, prev, meta["checks"], FLUID_KINDS, "fluids_dump")
                meta["valid"] = all(c["ok"] for c in meta["checks"])
        if args.scenario == "scripts_dump":
            prev = previous_valid_run(golden, jar_hash, meta["run_id"])
            if prev:
                # kinds added since the previous run are not compared with it (it has no lines for them)
                earlier = scripts_dump_kinds(read_snapshots(prev / "snapshots.jsonl")[0])
                shared = tuple(k for k in scripts_dump_kinds(rows) if k in earlier)
                check_body_repeat(rows, prev, meta["checks"], shared, "scripts_dump")
                meta["valid"] = all(c["ok"] for c in meta["checks"])
        if args.scenario == "tiles_dump":
            prev = previous_valid_run(golden, jar_hash, meta["run_id"])
            if prev:
                check_body_repeat(rows, prev, meta["checks"], ("sprite",), "tiles_dump")
                meta["valid"] = all(c["ok"] for c in meta["checks"])
        if args.scenario in MAP_SCENARIOS:
            prev = previous_valid_run(golden, jar_hash, meta["run_id"])
            if prev:
                check_body_repeat(rows, prev, meta["checks"], MAP_KINDS, "map_dump")
                meta["valid"] = all(c["ok"] for c in meta["checks"])
        if args.scenario == REGION_SCENARIO:
            prev = previous_valid_run(golden, jar_hash, meta["run_id"])
            if prev and json.loads((prev / "meta.json").read_text()).get("region") == args.region:
                check_body_repeat(rows, prev, meta["checks"], REGION_KINDS, "world_region")
                meta["valid"] = all(c["ok"] for c in meta["checks"])
        if args.scenario in API_SCENARIOS:
            prev = previous_valid_run(golden, jar_hash, meta["run_id"])
            if prev:
                check_body_repeat(rows, prev, meta["checks"], API_KINDS[args.scenario], args.scenario)
                meta["valid"] = all(c["ok"] for c in meta["checks"])
        if args.scenario in ITEMS_SCENARIOS:
            prev = previous_valid_run(golden, jar_hash, meta["run_id"])
            if prev:
                check_items_dump_repeat(rows, prev, meta["checks"], args.scenario == "items_dump")
                meta["valid"] = all(c["ok"] for c in meta["checks"])
        dest = golden / meta["run_id"] if meta["valid"] else golden / "discarded" / meta["run_id"]
        dest.mkdir(parents=True)
        guard.write_rows(dest / "snapshots.jsonl", rows)
        (dest / "meta.json").write_text(json.dumps(meta, indent=2) + "\n")
        if (cache / "server.log").stat().st_size > 2 * LOG_READ_BYTES:  # a runaway log is kept as head and tail only
            (dest / "server.log").write_text(guard.digest_log(cache / "server.log", LOG_INTERESTING).text)
        else:
            shutil.copy(cache / "server.log", dest / "server.log")
        for name in args.save_file:
            saved = cache / "Saves" / "Multiplayer" / SERVER_NAME / name
            if saved.exists():
                shutil.copy(saved, dest / name)
        if not args.keep_scratch:
            shutil.rmtree(cache, ignore_errors=True)
        print(f"run {meta['run_id']} attempt {attempt + 1}: {'VALID' if meta['valid'] else 'DISCARDED'} -> {dest}")
        for c in meta["checks"]:
            print(f"  [{'ok' if c['ok'] else 'FAIL'}] {c['check']}: {c['detail']}")
        print(f"  wall_s={meta['wall_s']} stop={meta['stop_method']} exit={meta['exit_status']}")
        print(f"  measured_rate={meta['measured_rate']}")
        final = meta
        if meta["valid"]:
            break
        print("  discarded: " + "; ".join(c["check"] for c in meta["checks"] if not c["ok"]))
    return 0 if final and final["valid"] else 1


if __name__ == "__main__":
    sys.exit(main())
