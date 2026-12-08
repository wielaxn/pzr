#!/usr/bin/env python3
"""The moodle panel in our window client, driven through the Lua of a played game (task DANGER-6): moodles from the character's body, then its death.

    python3 tools/parity/client_window/moodle_live.py [--out DIR] [--window WxH] [--size N] [--no-lock]

It starts `pz-client -nosound` on a private Xvfb under the client lock (the window_checks session: the game with no zombie, a scratch cache folder, real X input), sets
the character's statistics and part health with the Lua's own calls so that Sick, Panic, Pain and Injured show (and Bleeding when the Lua can set a bleeding part), takes
pictures, reads the levels back through `getMoodles():getMoodleLevel`, moves the pointer over a slot for the tooltip, then kills the character and takes pictures of the Dead
moodle. `result.json` has the levels read and the Lua errors of the client's log (the death event's error of the search manager among them when it is not fixed).
Pictures are `moodle_*.png` in OUT (default `.local/ui/ours_today/moodle_live`).
"""
import argparse
import json
import shutil
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import window_checks as wc  # noqa: E402
from right_click_menus import lua_errors, take_the_lock  # noqa: E402

ROOT = wc.ROOT
LEVEL_NAMES = ("BLEEDING", "INJURED", "PAIN", "SICK", "PANIC", "DEAD", "ZOMBIE", "FOOD_EATEN")
SETTLE_S = 3.0
PANEL_POINT = (1250, 190)
READ_LEVELS = (
    "local m = getSpecificPlayer(0):getMoodles() local out = {} "
    "for _, n in ipairs({%s}) do local t = MoodleType[n] if t then out[#out + 1] = n .. '=' .. tostring(m:getMoodleLevel(t)) end end "
    "return table.concat(out, ',')" % ", ".join(f"'{name}'" for name in LEVEL_NAMES)
)
SET_THE_BODY = (
    "local p = getSpecificPlayer(0) local bd = p:getBodyDamage() "
    "p:getStats():set(CharacterStat.FOOD_SICKNESS, 60) p:getStats():set(CharacterStat.PANIC, 40) "
    "for i = 0, 16 do bd:getBodyPart(BodyPartType.FromIndex(i)):SetHealth(95) end "
    "bd:getBodyPart(BodyPartType.Torso_Upper):setAdditionalPain(60) return 'set'"
)
TRY_BLEEDING = (
    "local bd = getSpecificPlayer(0):getBodyDamage() local done = {} "
    "for _, n in ipairs({'Hand_L', 'Hand_R', 'ForeArm_L', 'ForeArm_R'}) do local bp = bd:getBodyPart(BodyPartType[n]) "
    "done[#done + 1] = tostring(pcall(function() bp:setCut(true) bp:setBleedingTime(40) end)) end return table.concat(done, ',')"
)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(ROOT / ".local" / "ui" / "ours_today" / "moodle_live"))
    parser.add_argument("--window", default="1280x720", type=lambda t: tuple(int(v) for v in t.lower().split("x")))
    parser.add_argument("--size", type=int, default=1, help="the option moodleSize 1 to 6")
    parser.add_argument("--no-lock", action="store_true")
    args = parser.parse_args()
    args.scene, args.zooms, args.build = wc.COUNTER_SCENE, [100], False
    out = Path(args.out)
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    lock = None if args.no_lock else take_the_lock()
    if lock is None and not args.no_lock:
        print("blocked: the client lock stayed held")
        return 3
    session = wc.Session(args, out, debug=False)
    result = {"window": list(args.window)}
    try:
        session.boot()
        time.sleep(SETTLE_S)
        session.shot("moodle_none")
        result["levels_start"] = session.exec(READ_LEVELS)
        if args.size != 1:
            session.exec(f"getCore():setOptionMoodleSize({args.size}) return 'size'")
        result["bleeding_try"] = session.exec(TRY_BLEEDING)
        result["set_body"] = session.exec(SET_THE_BODY)
        time.sleep(SETTLE_S)
        session.shot("moodle_set")
        time.sleep(SETTLE_S * 2)
        session.shot("moodle_set_later")
        result["levels_set"] = session.exec(READ_LEVELS)
        session.move(PANEL_POINT, 0.8)
        session.shot("moodle_tooltip")
        session.park()
        result["kill"] = session.exec("getSpecificPlayer(0):Kill(nil) return tostring(getSpecificPlayer(0):isDead())")
        for seconds in (1.0, 3.0, 6.0):
            time.sleep(seconds if seconds == 1.0 else seconds - 1.0)
            session.shot(f"moodle_dead_{int(seconds)}s")
        result["levels_dead"] = session.exec(READ_LEVELS)
    except Exception as error:  # a harness that breaks says why
        result["error"] = repr(error)
        session.client.kill()
        session.client.wait()
    finally:
        session.stop()
    result["lua_errors"] = lua_errors(out)
    (out / "result.json").write_text(json.dumps(result, indent=1, default=str))
    print(json.dumps(result, indent=1, default=str)[:4000])
    return 1 if "error" in result else 0


if __name__ == "__main__":
    sys.exit(main())
