#!/usr/bin/env python3
"""Population research driver (spec writer; written for this project). Wraps tests/oracle/zombies/zrun.py: one scratch stock server, protocol bots,
Lua blocks run in the server, JSON lines in .local/golden/zombies/<label>-<run id>/.  Run it behind the guard:
  python3 tools/oracle/resource_guard.py run --role pop -- python3 tests/oracle/population/prun.py PHASE --label L [--sandbox K=V ...]
Phases: clock, respawn_seen, away (leave the area for hours and come back), kill_away, move_away, two_bots, events."""
import argparse, json, math, sys, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "zombies"))
import zrun  # noqa: E402

CLEAR = ("local zl = getCell():getZombieList() local n = 0 for i = zl:size() - 1, 0, -1 do local z = zl:get(i) z:removeFromWorld() z:removeFromSquare() n = n + 1 end "
         "emit('removed ' .. n)")
AGE = "emit(string.format('{\"age\":%.4f,\"nights\":%d,\"hour\":%.3f,\"mpd\":%.3f}', getGameTime():getWorldAgeHours(), getGameTime():getNightsSurvived(), getGameTime():getTimeOfDay(), getGameTime():getMinutesPerDay()))"


class P:
    def __init__(self, run):
        self.run, self.t0 = run, time.time()

    def census(self, tag, bot, radius=26):
        out = self.run.lua(zrun.census_lua(int(bot.x) // 8, int(bot.y) // 8, radius=radius))
        self.run.save(tag, [dict(o, ts=round(time.time() - self.t0, 1), bx=round(bot.x, 1), by=round(bot.y, 1)) for o in out if isinstance(o, dict)])
        zs = [o for o in out if isinstance(o, dict) and o.get("t") == "z"]
        ch = [o for o in out if isinstance(o, dict) and o.get("t") == "chunk"]
        age = self.age()
        self.run.event("census", tag=tag, zombies=len(zs), chunks=len(ch), bot=(round(bot.x, 1), round(bot.y, 1)), ts=round(time.time() - self.t0, 1), age=age)
        return zs, ch

    def age(self):
        out = self.run.lua(AGE)
        return out[0] if out and isinstance(out[0], dict) else None

    def set_mpd(self, minutes):
        return self.run.lua(f"getGameTime():setMinutesPerDay({minutes}) " + AGE)


def phase_clock(run):
    p = P(run)
    a = run.add_bot()
    time.sleep(run.args.warm)
    p.census("c0", a)
    run.event("mpd", out=p.set_mpd(run.args.mpd))
    for k in range(run.args.samples):
        time.sleep(run.args.interval)
        p.census(f"c{k+1}", a)


def phase_respawn_seen(run):
    """A loaded, watched area: census, clear all real zombies, run the clock fast, census every --interval s."""
    p = P(run)
    a = run.add_bot()
    time.sleep(run.args.warm)
    base, _ = p.census("s_start", a)
    run.event("mpd", out=p.set_mpd(run.args.mpd))
    run.event("clear", out=run.lua(CLEAR))
    p.census("s_cleared", a)
    for k in range(run.args.samples):
        time.sleep(run.args.interval)
        p.census(f"s_after{k}", a)


def walk(run, a, x, y):
    a.walk_speed = 8.0
    a.walk_to(x, y)
    a.wait_until(lambda: a.distance_to(x, y) < 3, 120, "walk")
    time.sleep(2)


def phase_away(run):
    """Leave the area for --hours game hours and come back. --mode: keep (leave the zombies), clear (remove them all first), hurt (set health 0.1 on all),
    shift (move every zombie 3 tiles east)."""
    p = P(run)
    a = run.add_bot()
    time.sleep(run.args.warm)
    x0, y0 = a.x, a.y
    base, _ = p.census("a_start", a)
    mode = run.args.mode
    if mode == "clear":
        run.event("clear", out=run.lua(CLEAR))
        p.census("a_cleared", a)
    elif mode == "hurt":
        run.event("hurt", out=run.lua("local zl = getCell():getZombieList() for i = 0, zl:size() - 1 do zl:get(i):setHealth(0.1) end emit('hurt ' .. zl:size())"))
        p.census("a_hurt", a)
    elif mode == "shift":
        run.event("shift", out=run.lua("local zl = getCell():getZombieList() for i = 0, zl:size() - 1 do local z = zl:get(i) z:setX(z:getX() + 3) z:setY(z:getY()) end emit('shifted ' .. zl:size())"))
        p.census("a_shifted", a)
    run.event("mpd", out=p.set_mpd(run.args.mpd))
    dx, dy = (float(v) for v in run.args.walk.split(","))
    walk(run, a, x0 + dx, y0 + dy)
    p.census("a_far", a)
    # wait until the clock has advanced by --hours
    age0 = p.age()["age"]
    while p.age()["age"] - age0 < run.args.hours:
        time.sleep(run.args.interval)
        p.census("a_wait", a)
    walk(run, a, x0, y0)
    for k in range(run.args.samples):
        p.census(f"a_back{k}", a)
        time.sleep(run.args.interval)


def trip(run, p, a, x0, y0, dx, dy, hours, tag):
    """Walk away by (dx, dy), stay until `hours` game hours passed since the start of the trip, come back, census (tag)."""
    age_leave = p.age()["age"]
    walk(run, a, x0 + dx, y0 + dy)
    far, _ = p.census(tag + "_far", a)
    while p.age()["age"] - age_leave < hours:
        time.sleep(3)
    age_turn = p.age()["age"]
    walk(run, a, x0, y0)
    time.sleep(run.args.warm)
    back, ch = p.census(tag + "_back", a)
    run.event("trip", tag=tag, age_leave=age_leave, age_turn=age_turn, age_back=p.age()["age"], far=len(far), back=len(back))
    return back


def phase_seq(run):
    """Stage 1: hurt the zombies of the home area, shift some, leave for --hours, return. Stage 2: remove all, leave for --hours, return, then watch."""
    p = P(run)
    a = run.add_bot()
    time.sleep(run.args.warm)
    x0, y0 = a.x, a.y
    dx, dy = (float(v) for v in run.args.walk.split(","))
    p.census("q0", a)
    run.event("mpd", out=p.set_mpd(run.args.mpd))
    run.event("modify", out=run.lua("local zl = getCell():getZombieList() local h, s = 0, 0 for i = 0, zl:size() - 1 do local z = zl:get(i) "
                                    "if i % 3 == 0 then z:setHealth(0.1) h = h + 1 end if i % 3 == 1 then z:setX(z:getX() + 2.5) s = s + 1 end end emit('hurt ' .. h .. ' shifted ' .. s)"))
    p.census("q1", a)
    trip(run, p, a, x0, y0, dx, dy, run.args.hours, "q2")
    if run.args.stage2:
        run.event("clear", out=run.lua(CLEAR))
        p.census("q3", a)
        trip(run, p, a, x0, y0, dx, dy, run.args.hours, "q4")
        for k in range(run.args.samples):
            time.sleep(run.args.interval)
            p.census(f"q5_{k}", a)


def goto(run, p, a, x, y):
    """Walk at the normal day length (a short walk in game time), then settle."""
    run.lua("getGameTime():setMinutesPerDay(90)")
    walk(run, a, x, y)
    time.sleep(1)


def stay(run, p, a, hours):
    """Stand still for `hours` game hours at the fast clock (the walk is not counted)."""
    run.lua(f"getGameTime():setMinutesPerDay({run.args.mpd})")
    age0 = p.age()["age"]
    while p.age()["age"] - age0 < hours:
        time.sleep(1.5)
    run.lua("getGameTime():setMinutesPerDay(90)")


def phase_matrix(run):
    """home -> P1 (east) -> home -> P1 -> home with stays of --holds hours at the places; census on arrival and before leaving; then (--clear 1)
    remove everything at home, stay --clear-hours at P1, come back and watch."""
    p = P(run)
    a = run.add_bot()
    time.sleep(run.args.warm)
    x0, y0 = a.x, a.y
    dx, dy = (float(v) for v in run.args.walk.split(","))
    holds = [float(h) for h in run.args.holds.split(",")]
    p.census("m_home0", a)
    here = "home"
    for k, h in enumerate(holds):
        # stay h hours at the current place, then move to the other place and census there
        stay(run, p, a, h)
        p.census(f"m_{k}_{here}_leave", a)
        if here == "home":
            goto(run, p, a, x0 + dx, y0 + dy)
            here = "p1"
        else:
            goto(run, p, a, x0, y0)
            here = "home"
        time.sleep(run.args.warm)
        p.census(f"m_{k}_{here}_arrive", a)
    if run.args.clear:
        if here != "home":
            goto(run, p, a, x0, y0)
            here = "home"
            time.sleep(run.args.warm)
            p.census("m_c_home_arrive", a)
        run.event("clear", out=run.lua(CLEAR))
        p.census("m_c_cleared", a)
        goto(run, p, a, x0 + dx, y0 + dy)
        stay(run, p, a, run.args.clear_hours)
        goto(run, p, a, x0, y0)
        time.sleep(run.args.warm)
        for k in range(run.args.samples):
            p.census(f"m_c_back{k}", a)
            time.sleep(run.args.interval)


def phase_peak(run):
    """World age at the first load of a place: set the clock to --nights before the bot joins, census at the spawn."""
    p = P(run)
    if run.args.nights:
        run.event("clock", out=run.lua(f"getGameTime():setNightsSurvived({run.args.nights}) " + AGE))
    a = run.add_bot()
    time.sleep(run.args.warm)
    for k in range(run.args.samples):
        p.census(f"k{k}", a)
        time.sleep(run.args.interval)


def phase_two(run):
    """Two bots: A at the spawn, B walks --walk tiles away; census around both (each census lists the loaded chunks and zombies near its bot)."""
    p = P(run)
    a = run.add_bot("botA")
    b = run.add_bot("botB")
    time.sleep(run.args.warm)
    x0, y0 = b.x, b.y
    run.event("positions", a=(a.x, a.y), b=(b.x, b.y))
    p.census("t_a0", a)
    dx, dy = (float(v) for v in run.args.walk.split(","))
    b.walk_speed = 8.0
    b.walk_to(x0 + dx, y0 + dy)
    b.wait_until(lambda: b.distance_to(x0 + dx, y0 + dy) < 3, 120, "walk")
    time.sleep(run.args.warm)
    p.census("t_a1", a)
    p.census("t_b1", b)
    # B leaves the server: its area becomes records again
    b.close()
    time.sleep(run.args.interval)
    p.census("t_a2", a)
    p.census("t_b2_nobody", a, radius=26)
    events(run, p, a)


def console(run, text, wait=3):
    run.proc.stdin.write((text + "\n").encode())
    run.proc.stdin.flush()
    time.sleep(wait)


def events(run, p, a):
    """World events from the server console: list the commands, call the helicopter, gunshot and alarm commands, census before and after."""
    console(run, "help", 4)
    p.census("e0", a)
    out = run.lua("local r = {} for _, n in ipairs({'getHelicopter','getWorldHelicopter','getHeli','getMetaGame','getZombiePopulationManager','getVirtualZombieManager'}) do "
                  "local ok, v = pcall(function() return _G[n] ~= nil end) r[#r + 1] = n .. '=' .. tostring(ok and v) end emit(table.concat(r, ' '))")
    run.event("globals", out=out)
    for cmd in ("chopper", "gunshot", "alarm"):
        console(run, cmd, 5)
        p.census("e_" + cmd, a)
    time.sleep(15)
    p.census("e_late", a)


def phase_events(run):
    p = P(run)
    a = run.add_bot()
    time.sleep(run.args.warm)
    events(run, p, a)


PHASES = {"events": phase_events, "peak": phase_peak, "two": phase_two, "matrix": phase_matrix, "seq": phase_seq, "clock": phase_clock, "respawn_seen": phase_respawn_seen, "away": phase_away}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("phase")
    ap.add_argument("--port", type=int, default=27695)
    ap.add_argument("--seed", default="pzr")
    ap.add_argument("--spawn", default="10640,9400")
    ap.add_argument("--sandbox", action="append", default=[])
    ap.add_argument("--ini", action="append", default=[])
    ap.add_argument("--server-arg", action="append", default=[])
    ap.add_argument("--samples", type=int, default=4)
    ap.add_argument("--interval", type=float, default=10)
    ap.add_argument("--warm", type=float, default=10)
    ap.add_argument("--label", default=None)
    ap.add_argument("--walk", default="200,0")
    ap.add_argument("--mpd", type=float, default=1)
    ap.add_argument("--hours", type=float, default=24)
    ap.add_argument("--mode", default="keep")
    ap.add_argument("--nights", type=int, default=0)
    ap.add_argument("--holds", default="3,12,36")
    ap.add_argument("--clear", type=int, default=1)
    ap.add_argument("--clear-hours", type=float, default=48)
    ap.add_argument("--stage2", type=int, default=1)
    ap.add_argument("--debug", action="store_true")
    ap.add_argument("--keep-scratch", action="store_true")
    args = ap.parse_args()
    run = zrun.Run(args, args.label or args.phase)
    try:
        run.start_server()
        PHASES[args.phase](run)
    finally:
        run.close()
    print("done", run.out)


if __name__ == "__main__":
    main()
