#!/usr/bin/env python3
"""Population wave driver (spec writer / harness author; written for this project). One persistent scratch stock dedicated server (probe mod PzrZed.lua),
protocol bots, and a folder of job files that are run one after the other against the same world, so one slot and one server start serve many experiments.

  python3 tools/oracle/resource_guard.py run --role pop -- python3 tests/oracle/pop_wave/pw.py serve --label PW1 [--sandbox K=V ...] [--spawn X,Y]

A job is a file `tests/oracle/pop_wave/jobs/NAME.py` (or the folder given by --jobs) that defines `def job(S):` and uses the session helper S
(census, go, stay, clear, opt, sound, age, log ...). Jobs run in the order of their names; a finished job is renamed `NAME.py.done` (or `.err` with the
traceback in `NAME.err.txt`). The file `STOP` in the folder ends the server; with no job for --idle-s seconds the server stops by itself (releases the slot).
Output: `.local/golden/zombies/<label>-<run id>/` (lines.jsonl with one set per census named `JOB.tag`, events.jsonl). Never touches ~/Zomboid."""
import argparse, json, math, sys, time, traceback
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "zombies"))
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "population"))
import zrun  # noqa: E402
import prun  # noqa: E402

HOME = (10640.5, 9400.5)
DEFAULT_WALK_SPEED = 12.0


class Abort(Exception):
    pass


class Session:
    def __init__(self, run):
        self.run = run
        self.p = prun.P(run)
        self.bot = None
        self.job = "init"
        self.walk_speed = 8.0
        self.walk_hop = 150.0
        self.jobdir = None
        self.log_offset = 0

    # ---- plumbing
    def log(self, kind, **kw):
        self.run.event(kind, job=self.job, **kw)

    def lua(self, text, wait=60):
        return self.run.lua(text, wait=wait)

    def ensure_bot(self, user="botA"):
        b = self.bot
        if b is not None and getattr(b, "phase", "") == "in_world":
            return b
        self.bot = self.run.add_bot(user)
        time.sleep(2)
        self.protect()
        return self.bot

    PROTECT_LUA = ("local p = getOnlinePlayers():get(0) local r = {} "
                   "for _, f in ipairs({'setGodMod', 'setInvincible', 'setZombiesDontAttack', 'setNoClip'}) do "
                   "if f ~= 'setNoClip' then local ok, e = pcall(function() p[f](p, true) end) r[#r + 1] = f .. '=' .. tostring(ok) end end emit(table.concat(r, ' '))")

    def protect(self):
        """Keep the bot alive: god mode, invincible, zombies do not attack (a dead bot has no loaded area and every later census is empty)."""
        try:
            out = self.lua(self.PROTECT_LUA)
            self.log("protect", out=out)
        except Exception as e:  # noqa: BLE001
            self.log("protect_failed", error=str(e)[:120])

    def alive(self):
        """If the player is dead (or the bot is not in the world) connect again; returns True when a new bot was made."""
        try:
            out = self.lua("local ps = getOnlinePlayers() if ps:size() == 0 then emit('none') else emit(tostring(ps:get(0):isDead())) end")
        except Exception:  # noqa: BLE001
            out = ["error"]
        if out and out[0] is False:
            return False
        self.log("bot_dead_or_gone", out=out)
        try:
            if self.bot is not None:
                self.bot.close()
        except Exception:  # noqa: BLE001
            pass
        self.bot = None
        self.ensure_bot()
        return True

    def age(self):
        a = self.p.age()
        return a["age"] if a else None

    def mpd(self, minutes):
        return self.p.set_mpd(minutes)

    # ---- options
    def opt(self, name, value):
        """Set a sandbox option of the running server and read it back."""
        v = ("true" if value else "false") if isinstance(value, bool) else repr(value) if isinstance(value, str) else value
        out = self.lua(f"local o = getSandboxOptions():getOptionByName('{name}') o:setValue({v}) emit(tostring(o:getValue()))")
        self.log("opt", name=name, value=value, readback=out)
        return out

    def get_opt(self, name):
        out = self.lua(f"emit(tostring(getSandboxOptions():getOptionByName('{name}'):getValue()))")
        return out[0] if out else None

    # ---- the world
    LOG_WORDS = ("hopper", "larm", "unshot", "eta event", "etaevent", "Heli", "heli", "Kicked", "kick")

    def scan_log(self):
        """Log the new lines of the server log that mention events (helicopter, alarm, gunshot, meta) or kicks."""
        try:
            f = open(self.run.cache / "server.log", "rb")
            f.seek(self.log_offset)
            data = f.read(400000)
            self.log_offset += len(data)
            f.close()
        except OSError:
            return
        for line in data.decode("utf-8", "replace").splitlines():
            if any(w in line for w in self.LOG_WORDS) and "command entered" not in line:
                self.log("server_log", line=line[:240], age=None)

    def census(self, tag, radius=26, bot=None):
        self.check_abort()
        self.scan_log()
        if bot is None:
            self.alive()
        b = bot or self.ensure_bot()
        zs, ch = self.p.census(f"{self.job}.{tag}", b, radius=radius)
        return zs, ch

    def check_abort(self):
        if self.jobdir is not None and (self.jobdir / "ABORT").exists():
            raise Abort("ABORT file")

    def walk(self, x, y, bot=None, timeout=240):
        self.check_abort()
        b = bot or self.ensure_bot()
        b.walk_speed = self.walk_speed
        # hops: long straight walks are cut into pieces so that a failed piece is seen early
        while math.hypot(x - b.x, y - b.y) > 2:
            d = math.hypot(x - b.x, y - b.y)
            if d > self.walk_hop:
                tx, ty = b.x + (x - b.x) * self.walk_hop / d, b.y + (y - b.y) * self.walk_hop / d
            else:
                tx, ty = x, y
            b.walk_to(tx, ty)
            try:
                ok = b.wait_until(lambda: b.distance_to(tx, ty) < 2.5, timeout, "walk")
            except Exception as e:  # noqa: BLE001  (a kick or a closed connection: reconnect and report)
                self.log("walk_error", error=str(e)[:200], x=x, y=y)
                self.bot = None
                self.ensure_bot()
                return False
            if not ok:
                self.log("walk_failed", x=x, y=y, at=(round(b.x, 1), round(b.y, 1)))
                return False
        return True

    def go(self, x, y, settle=1.5, bot=None):
        """Walk at the normal day length (the walk costs a few game minutes), then settle."""
        self.mpd(90)
        ok = self.walk(x, y, bot=bot)
        time.sleep(settle)
        return ok

    def stay(self, hours, poll=1.2):
        """Fast clock until `hours` game hours have passed since the call; returns (age at start, age at end)."""
        a0 = self.age()
        self.mpd(1)
        while self.age() - a0 < hours:
            time.sleep(poll)
        a1 = self.age()
        self.mpd(90)
        self.log("stay", hours=hours, age0=a0, age1=a1)
        return a0, a1

    def clear(self, cond="true"):
        """Remove the real zombies of the cell for which the Lua expression `cond` (variable z) is true; returns the count removed."""
        out = self.lua("local zl = getCell():getZombieList() local n = 0 for i = zl:size() - 1, 0, -1 do local z = zl:get(i) "
                       f"if {cond} then z:removeFromWorld() z:removeFromSquare() n = n + 1 end end emit(tostring(n))")
        self.log("clear", cond=cond, out=out, age=self.age())
        return out

    def trip(self, tag, hours, away=(300, 0), clear="true", pre=True, cleared=True, warm=3.0, again=8.0, bot=None):
        """From the bot's present square (home): census (pre), remove the zombies for which `clear` holds (None: keep), walk `away` tiles,
        stay `hours` game hours, walk back, census after `warm` s and again after `again` s. Returns the censuses of the return."""
        b = bot or self.ensure_bot()
        hx, hy = b.x, b.y
        if pre:
            self.census(tag + "_pre", bot=b)
        if clear:
            self.clear(clear)
            if cleared:
                self.census(tag + "_cleared", bot=b)
        self.go(hx + away[0], hy + away[1], bot=b)
        self.stay(hours)
        self.go(hx, hy, settle=warm, bot=b)
        back = self.census(tag + "_back", bot=b)
        if again:
            time.sleep(again)
            self.census(tag + "_back2", bot=b)
        return back

    INDOOR_LUA = ("local zl = getCell():getZombieList() for i = 0, zl:size() - 1 do local z = zl:get(i) local sq = z:getCurrentSquare() "
                  "if sq and sq:getRoom() then local r = sq:getRoom() local nm, bid, rid, rn = '', -1, -1, -1 "
                  "pcall(function() nm = r:getName() end) pcall(function() bid = r:getBuilding():getID() end) pcall(function() rid = r:getRoomDef():getID() end) "
                  "pcall(function() rn = r:getRoomDef():getArea() end) "
                  "emit(string.format('{\"t\":\"in\",\"x\":%.2f,\"y\":%.2f,\"name\":\"%s\",\"bid\":%s,\"rid\":%s,\"area\":%s,\"out\":\"%s\"}', "
                  "z:getX(), z:getY(), tostring(nm), tostring(bid), tostring(rid), tostring(rn), tostring(z:getOutfitName()))) end end")

    def indoor(self, tag):
        out = self.lua(self.INDOOR_LUA)
        self.run.save(f"{self.job}.{tag}.indoor", [o for o in out if isinstance(o, dict)])
        return out

    def sound(self, x, y, radius=100, volume=100, z=0):
        out = self.lua(f"addSound(nil, {int(x)}, {int(y)}, {z}, {radius}, {volume}) emit('sound')")
        self.log("sound", x=x, y=y, radius=radius, volume=volume)
        return out

    GRID_LUA = ("local mg = getWorld():getMetaGrid() local x0, y0, x1, y1 = {x0}, {y0}, {x1}, {y1} "
                "for bx = x0, x1 - 1, {block} do for by = y0, y1 - 1, {block} do local sum, nz = 0, 0 "
                "for cx = bx, bx + {block} - 1, 8 do for cy = by, by + {block} - 1, 8 do local d = mg:getChunkDataFromTile(cx, cy) "
                "if d then local v = d:getUnadjustedZombieIntensity() sum = sum + v if v > 0 then nz = nz + 1 end end end end "
                "emit(string.format('{{\"t\":\"blk\",\"x\":%d,\"y\":%d,\"sum\":%d,\"nz\":%d}}', bx, by, sum, nz)) end end")

    def blocks(self, tag, x0, y0, x1, y1, block=64):
        """Stored intensity per `block`-tile block (sum and number of non-zero chunks) of the rectangle, loaded or not."""
        out = self.lua(self.GRID_LUA.format(x0=x0, y0=y0, x1=x1, y1=y1, block=block), wait=240)
        self.run.save(f"{self.job}.{tag}", [o for o in out if isinstance(o, dict)])
        return out

    def intensity(self, tag, bx, by, radius_chunks=40):
        """The stored intensity of every non-zero chunk within radius_chunks of the square (bx, by), loaded or not."""
        c0x, c0y = int(bx) // 8, int(by) // 8
        out = self.lua("local mg = getWorld():getMetaGrid() "
                       f"for cx = {c0x - radius_chunks}, {c0x + radius_chunks} do for cy = {c0y - radius_chunks}, {c0y + radius_chunks} do "
                       "local d = mg:getChunkDataFromTile(cx * 8, cy * 8) if d then local v = d:getUnadjustedZombieIntensity() if v ~= 0 then "
                       "emit(string.format('{\"t\":\"ichunk\",\"cx\":%d,\"cy\":%d,\"int\":%d}', cx, cy, v)) end end end end", wait=240)
        self.run.save(f"{self.job}.{tag}", [o for o in out if isinstance(o, dict)])
        return out

    def console(self, text, wait=3):
        prun.console(self.run, text, wait)
        self.log("console", text=text)


def run_jobs(S, jobdir, idle_s):
    jobdir.mkdir(parents=True, exist_ok=True)
    last = time.time()
    while True:
        if (jobdir / "STOP").exists():
            S.log("stop", why="STOP file")
            return
        pending = sorted(p for p in jobdir.glob("*.py"))
        if not pending:
            if time.time() - last > idle_s:
                S.log("stop", why="idle")
                return
            time.sleep(2)
            continue
        f = pending[0]
        name = f.stem
        S.job = name
        S.log("job_start", file=f.name)
        t0 = time.time()
        text = f.read_text()
        try:
            S.walk_speed = DEFAULT_WALK_SPEED
            env = {"__name__": "job"}
            exec(compile(text, str(f), "exec"), env)
            env["job"](S)
            suffix = ".py.done"
            S.log("job_done", seconds=round(time.time() - t0, 1))
        except Exception:  # noqa: BLE001
            tb = traceback.format_exc()
            try:
                (jobdir / (name + ".err.txt")).write_text(tb)
            except OSError:
                pass
            S.log("job_error", tb=tb[-900:])
            suffix = ".py.err"
        try:
            f.rename(f.with_suffix(suffix))
        except OSError:
            pass
        (jobdir / "ABORT").unlink(missing_ok=True)
        last = time.time()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd")
    ap.add_argument("--port", type=int, default=27760)
    ap.add_argument("--seed", default="pzr")
    ap.add_argument("--spawn", default="10640,9400")
    ap.add_argument("--sandbox", action="append", default=[])
    ap.add_argument("--ini", action="append", default=[])
    ap.add_argument("--server-arg", action="append", default=[])
    ap.add_argument("--label", default="PW")
    ap.add_argument("--jobs", default=str(Path(__file__).resolve().parent / "jobs"))
    ap.add_argument("--idle-s", type=float, default=900)
    ap.add_argument("--warm", type=float, default=10)
    ap.add_argument("--debug", action="store_true")
    ap.add_argument("--keep-scratch", action="store_true")
    ap.add_argument("--samples", type=int, default=4)
    ap.add_argument("--interval", type=float, default=10)
    args = ap.parse_args()
    run = zrun.Run(args, args.label)
    try:
        run.start_server()
        S = Session(run)
        S.jobdir = Path(args.jobs)
        S.ensure_bot()
        time.sleep(args.warm)
        run.event("serving", jobs=args.jobs)
        run_jobs(S, Path(args.jobs), args.idle_s)
    finally:
        run.close()
    print("done", run.out)


if __name__ == "__main__":
    main()
