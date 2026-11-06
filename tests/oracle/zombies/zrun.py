#!/usr/bin/env python3
"""Zombie research driver (spec writer, written for this project): one scratch stock dedicated server with the probe mod
PzrZed.lua, one protocol bot, Lua blocks run in the server, JSON lines written to .local/golden/zombies/<run id>/.

    python3 tests/oracle/zombies/zrun.py PHASE [--port N] [--seed S] [--spawn X,Y] [--sandbox Name=value ...] [--ini K=V ...]

Phases are functions at the bottom of the file. Never touches ~/Zomboid; the server is stopped by its exact process group.
"""
import argparse, json, math, os, shutil, signal, subprocess, sys, time, tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
from bot import Bot  # noqa: E402

MOD_FILE = Path(__file__).with_name("PzrZed.lua")
MOD_ID, SERVER_NAME = "pzr_zed", "pzr_zed"
INI = """Mods={mods}
Map=Muldraugh, KY
Open=true
UPnP=false
PauseEmpty=false
DefaultPort={port}
UDPPort={udp}
SpawnPoint={spawn},0
"""


class Run:
    def __init__(self, args, label):
        self.args = args
        cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
        self.inst = Path(cfg["install"]["oracle"])
        self.run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
        self.out = ROOT / ".local" / "golden" / "zombies" / f"{label}-{self.run_id}"
        self.out.mkdir(parents=True)
        self.cache = Path(cfg["scratch"]["runs"]) / f"zed-{self.run_id}"
        self.proc = None
        self.bots = []
        self.cmd_n = 0
        self.events = open(self.out / "events.jsonl", "w")
        self.lines = open(self.out / "lines.jsonl", "w")

    def start_server(self):
        a = self.args
        mod = self.cache / "mods" / MOD_ID
        (self.cache / "Server").mkdir(parents=True)
        (self.cache / "Lua").mkdir()
        for d in ("common/media", "42/media/lua/server"):
            (mod / d).mkdir(parents=True)
        (mod / "42" / "mod.info").write_text(f"name=PZR Zed Probe\nid={MOD_ID}\ndescription=Zombie probe. Test use only.\n")
        shutil.copy(MOD_FILE, mod / "42/media/lua/server/PzrZed.lua")
        if a.debug:
            shutil.copy(MOD_FILE.with_name("PzrZedDebug.lua"), mod / "42/media/lua/server/PzrZedDebug.lua")
        (self.cache / "Server" / f"{SERVER_NAME}.ini").write_text(INI.format(mods=MOD_ID, port=a.port, udp=a.port + 1, spawn=a.spawn) + "".join(
            kv + "\n" for kv in a.ini))
        sb = dict(kv.split("=", 1) for kv in a.sandbox)
        flat = {k: v for k, v in sb.items() if "." not in k}
        sub = {}
        for k, v in sb.items():
            if "." in k:
                t, n = k.split(".", 1)
                sub.setdefault(t, {})[n] = v
        text = "SandboxVars = {\n" + "".join(f"    {k} = {v},\n" for k, v in flat.items())
        for t, d in sub.items():
            text += f"    {t} = {{ " + ", ".join(f"{k} = {v}" for k, v in d.items()) + " },\n"
        (self.cache / "Server" / f"{SERVER_NAME}_SandboxVars.lua").write_text(text + "}\n")
        argv = ["bash", str(self.inst / "start-server.sh"), f"-cachedir={self.cache}", "-servername", SERVER_NAME,
                "-adminpassword", "pzr-zed", "-nosteam", f"-seed={a.seed}"] + a.server_arg
        log = open(self.cache / "server.log", "wb")
        env = dict(os.environ)
        if a.debug:
            env["JAVA_TOOL_OPTIONS"] = "-Ddebug=true"
        self.proc = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=log, stderr=subprocess.STDOUT, start_new_session=True, env=env)
        t0 = time.time()
        while time.time() - t0 < 240:
            time.sleep(1)
            if any(r.get("kind") == "start" for r in self.read_out()):
                return
            if self.proc.poll() is not None:
                break
        raise RuntimeError("server did not start")

    def stop_server(self):
        if self.proc and self.proc.poll() is None:
            try:
                self.proc.stdin.write(b"quit\n")
                self.proc.stdin.flush()
                self.proc.wait(40)
            except Exception:  # noqa: BLE001
                pass
        if self.proc and self.proc.poll() is None:
            os.killpg(self.proc.pid, signal.SIGTERM)
            try:
                self.proc.wait(20)
            except subprocess.TimeoutExpired:
                os.killpg(self.proc.pid, signal.SIGKILL)

    def read_out(self):
        p = self.cache / "Lua" / "pzr_zed_out.txt"
        if not p.exists():
            return []
        rows = []
        for line in p.read_text(errors="replace").splitlines():
            try:
                rows.append(json.loads(line))
            except ValueError:
                pass
        return rows

    def lua(self, text, wait=40):
        """Run a Lua block in the server; returns the parsed JSON of its out lines (a string that is not JSON stays a string)."""
        self.cmd_n += 1
        cid = f"c{self.cmd_n}"
        with open(self.cache / "Lua" / "pzr_zed_cmd.txt", "a") as f:
            f.write(f"--@@ {cid}\nlocal emit = ...\n{text}\n")
        t0 = time.time()
        while time.time() - t0 < wait:
            rows = self.read_out()
            if any(r.get("kind") == "done" and r.get("id") == cid for r in rows):
                out = []
                for r in rows:
                    if r.get("id") == cid and r.get("kind") == "out":
                        try:
                            out.append(json.loads(r["text"]))
                        except ValueError:
                            out.append(r["text"])
                    elif r.get("id") == cid and r.get("kind") == "err":
                        out.append("ERR " + r["text"])
                return out
            time.sleep(0.25)
        raise RuntimeError(f"server command {cid} did not finish")

    def add_bot(self, user="botA", **kw):
        b = Bot("127.0.0.1", self.args.port, user, "pw" + user, forename=user, surname="Zed", keep_packets=0, **kw)
        b.connect(240)
        ok = b.wait_for_world(240)
        self.event("bot_in_world", user=user, ok=ok, pos=(round(b.x, 2), round(b.y, 2)), online_id=b.online_id, chunks=len(b.chunks_loaded))
        self.bots.append(b)
        return b

    def event(self, kind, **kw):
        self.events.write(json.dumps({"kind": kind, "t": round(time.time(), 3), **kw}) + "\n")
        self.events.flush()
        print(json.dumps({"kind": kind, **kw})[:300], flush=True)

    def save(self, name, rows):
        for r in rows:
            self.lines.write(json.dumps({"set": name, **r} if isinstance(r, dict) else {"set": name, "text": r}) + "\n")
        self.lines.flush()

    def close(self):
        for b in self.bots:
            try:
                b.close()
            except Exception:  # noqa: BLE001
                pass
        self.stop_server()
        self.events.close()
        self.lines.close()
        shutil.copy(self.cache / "server.log", self.out / "server.log")
        if not self.args.keep_scratch:
            shutil.rmtree(self.cache, ignore_errors=True)


def census_lua(cx0, cy0, radius=24, debug=False):
    """Lua text: every chunk the server has loaded within `radius` chunks of (cx0, cy0) with its stored intensity, then the cell's zombies."""
    return ("local mg = getWorld():getMetaGrid() local cell = getCell() "
            f"for cx = {cx0 - radius}, {cx0 + radius} do for cy = {cy0 - radius}, {cy0 + radius} do "
            "local ch = cell:getGridSquare(cx*8, cy*8, 0) if ch then local d = mg:getChunkDataFromTile(cx*8, cy*8) "
            "emit(string.format('{\"t\":\"chunk\",\"cx\":%d,\"cy\":%d,\"int\":%d}', cx, cy, d and d:getUnadjustedZombieIntensity() or -1)) end end end "
            f"local mg2 = getWorld():getMetaGrid() local seen = {{}} for cx = {cx0 - radius}, {cx0 + radius}, 8 do for cy = {cy0 - radius}, {cy0 + radius}, 8 do "
            "local ax, ay = math.floor(cx / 32), math.floor(cy / 32) if not seen[ax .. ',' .. ay] then seen[ax .. ',' .. ay] = true "
            "local c = mg2:getCellData(ax, ay) if c then local sum, nz = 0, 0 for i = 0, 1023 do local v = c:getChunk(i):getUnadjustedZombieIntensity() sum = sum + v if v > 0 then nz = nz + 1 end end "
            "emit(string.format('{\"t\":\"cell\",\"ax\":%d,\"ay\":%d,\"sum\":%d,\"nz\":%d}', ax, ay, sum, nz)) end end end end "
            "PzrZedList(emit, 'z') " + ("PzrZedStats(emit, 's')" if debug else ""))


def phase_census(run):
    """Default-population census: the bot stands, the cell's zombies are listed at intervals."""
    a = run.add_bot()
    cx0, cy0 = int(a.x) // 8, int(a.y) // 8
    run.event("chunks", bot_chunks=len(a.chunks_loaded))
    time.sleep(run.args.warm)
    t_start = time.time()
    for k in range(run.args.samples):
        out = run.lua(census_lua(cx0, cy0, debug=run.args.debug))
        run.save(f"census{k}", [dict(o, ts=round(time.time() - t_start, 1)) for o in out if isinstance(o, dict)])
        zs = [o for o in out if isinstance(o, dict) and o.get("t") == "z"]
        run.event("census", k=k, zombies=len(zs), ts=round(time.time() - t_start, 1))
        time.sleep(run.args.interval)


def phase_lua(run):
    """Run Lua files (--lua-file, repeatable) once the bot is in the world; the out lines are printed and saved."""
    a = run.add_bot()
    time.sleep(run.args.interval)
    for f in run.args.lua_file:
        out = run.lua(Path(f).read_text(), wait=run.args.wait)
        run.save(Path(f).stem, out)
        for o in out[:run.args.show]:
            print(json.dumps(o)[:400])


def phase_walk(run):
    """Virtual versus real: census at the start, while the bot walks away at 8 tiles per second (--walk dx,dy tiles) and back."""
    a = run.add_bot()
    time.sleep(run.args.warm)
    dx, dy = (float(v) for v in run.args.walk.split(","))
    x0, y0 = a.x, a.y
    t0 = time.time()

    def take(tag):
        out = run.lua(census_lua(int(a.x) // 8, int(a.y) // 8, radius=26))
        run.save(tag, [dict(o, ts=round(time.time() - t0, 1), bx=round(a.x, 1), by=round(a.y, 1)) for o in out if isinstance(o, dict)])
        zs = [o for o in out if isinstance(o, dict) and o.get("t") == "z"]
        ch = [o for o in out if isinstance(o, dict) and o.get("t") == "chunk"]
        run.event("walk_census", tag=tag, zombies=len(zs), chunks=len(ch), bot=(round(a.x, 1), round(a.y, 1)), ts=round(time.time() - t0, 1))

    take("w_start")
    a.walk_speed = 8.0
    a.walk_to(x0 + dx, y0 + dy)
    k = 0
    while True:
        time.sleep(run.args.interval)
        k += 1
        take(f"w_out{k}")
        if abs(a.x - (x0 + dx)) < 3 and abs(a.y - (y0 + dy)) < 3:
            break
    time.sleep(run.args.interval)
    take("w_far")
    a.walk_to(x0, y0)
    k = 0
    while True:
        time.sleep(run.args.interval)
        k += 1
        take(f"w_back{k}")
        if abs(a.x - x0) < 3 and abs(a.y - y0) < 3:
            break
    time.sleep(run.args.interval)
    take("w_end")


def phase_respawn(run):
    """Respawn: census, remove every real zombie of the cell, move the world clock on by --jump-days nights, census every --interval s."""
    a = run.add_bot()
    time.sleep(run.args.warm)
    t0 = time.time()
    cx0, cy0 = int(a.x) // 8, int(a.y) // 8

    def take(tag):
        out = run.lua(census_lua(cx0, cy0, radius=26))
        run.save(tag, [dict(o, ts=round(time.time() - t0, 1)) for o in out if isinstance(o, dict)])
        zs = [o for o in out if isinstance(o, dict) and o.get("t") == "z"]
        run.event("respawn_census", tag=tag, zombies=len(zs), ts=round(time.time() - t0, 1))

    take("r_start")
    out = run.lua("local zl = getCell():getZombieList() local n = 0 for i = zl:size() - 1, 0, -1 do local z = zl:get(i) z:removeFromWorld() z:removeFromSquare() n = n + 1 end "
                  "emit('removed ' .. n) emit('age ' .. getGameTime():getWorldAgeHours())")
    run.event("removed", out=out)
    take("r_cleared")
    out = run.lua(f"local gt = getGameTime() gt:setNightsSurvived(gt:getNightsSurvived() + {run.args.jump_days}) emit('age ' .. gt:getWorldAgeHours())")
    run.event("clock", out=out)
    for k in range(run.args.samples):
        time.sleep(run.args.interval)
        take(f"r_after{k}")


def phase_horde(run):
    """Horde: createHordeFromTo(spawn -> target, count) with the spawn --horde-offset tiles east of the bot and the target at the bot."""
    a = run.add_bot()
    time.sleep(run.args.warm)
    t0 = time.time()
    cx0, cy0 = int(a.x) // 8, int(a.y) // 8
    x, y = int(a.x), int(a.y)
    sx, sy = x + run.args.horde_offset, y

    def take(tag):
        out = run.lua(census_lua(cx0, cy0, radius=26))
        run.save(tag, [dict(o, ts=round(time.time() - t0, 1)) for o in out if isinstance(o, dict)])
        zs = [o for o in out if isinstance(o, dict) and o.get("t") == "z"]
        return zs

    base = take("h_base")
    run.event("horde_base", zombies=len(base), spawn=(sx, sy), target=(x, y))
    out = run.lua(f"createHordeFromTo({sx}, {sy}, {x}, {y}, {run.args.horde_count}) emit('horde called')")
    run.event("horde_called", out=out, count=run.args.horde_count)
    for k in range(run.args.samples):
        time.sleep(run.args.interval)
        zs = take(f"h_{k}")
        near = sum(1 for z in zs if math.hypot(z["x"] - x, z["y"] - y) < 40)
        far_east = sum(1 for z in zs if z["x"] > x + 40)
        run.event("horde_census", k=k, zombies=len(zs), new=len(zs) - len(base), within40=near, east_of_40=far_east, ts=round(time.time() - t0, 1))


def lua_table(value):
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    import sim  # noqa: E402  (lua_literal)
    return sim.lua_literal(value)


def phase_arena(run):
    """Navigation arenas: --cases FILE (one scenario per line, spec/sim/navigation.md). Each case builds its arena and asks for its paths."""
    a = run.add_bot()
    time.sleep(run.args.warm)
    arena_lua = Path(__file__).with_name("arena.lua").read_text()
    for line in Path(run.args.cases).read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        case = json.loads(line)
        ar = dict(case["setup"]["arena"])
        ar["id"] = case["id"]
        ar["queries"] = [[st["from"][0], st["from"][1], st["to"][0], st["to"][1], st.get("actor", "zombie")] for st in case["steps"] if st["op"] == "path"]
        ar["ticks"] = case.get("ticks", 150)
        run.cmd_n += 1
        cid = f"c{run.cmd_n}"
        with open(run.cache / "Lua" / "pzr_zed_cmd.txt", "a") as f:
            f.write(f"--@@ {cid}\nlocal emit = ...\nARENA = {lua_table(ar)}\n{arena_lua}\n")
        t0 = time.time()
        rows = []
        while time.time() - t0 < run.args.wait:
            rows = [r for r in run.read_out() if r.get("id") == cid]
            if any("arena_end" in r.get("text", "") or "noarena" in r.get("text", "") for r in rows if r.get("kind") == "out") or any(r.get("kind") == "err" for r in rows):
                break
            time.sleep(0.5)
        out = []
        for r in rows:
            if r.get("kind") == "out":
                try:
                    out.append(json.loads(r["text"]))
                except ValueError:
                    out.append(r["text"])
            elif r.get("kind") == "err":
                out.append({"kind": "error", "text": r["text"]})
        run.save("arena", [dict(o, case=case["id"]) if isinstance(o, dict) else o for o in out])
        run.event("arena_case", id=case["id"], lines=len(out), queries=[(o.get("result"), o.get("len")) for o in out if isinstance(o, dict) and o.get("kind") == "query"])


PHASES = {"horde": phase_horde, "respawn": phase_respawn, "census": phase_census, "lua": phase_lua, "walk": phase_walk, "arena": phase_arena}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("phase")
    ap.add_argument("--port", type=int, default=27690)
    ap.add_argument("--seed", default="pzr")
    ap.add_argument("--spawn", default="10640,9400")
    ap.add_argument("--sandbox", action="append", default=[])
    ap.add_argument("--ini", action="append", default=[])
    ap.add_argument("--server-arg", action="append", default=[])
    ap.add_argument("--samples", type=int, default=4)
    ap.add_argument("--interval", type=float, default=10)
    ap.add_argument("--warm", type=float, default=10, help="seconds between the bot being in the world and the first census")
    ap.add_argument("--label", default=None)
    ap.add_argument("--walk", default="100,0")
    ap.add_argument("--jump-days", type=int, default=3)
    ap.add_argument("--horde-offset", type=int, default=150)
    ap.add_argument("--horde-count", type=int, default=30)
    ap.add_argument("--cases", default=None, help="arena phase: scenario file")
    ap.add_argument("--debug", action="store_true", help="server in debug mode (private fields readable through PzrZedDebug.lua)")
    ap.add_argument("--lua-file", action="append", default=[])
    ap.add_argument("--wait", type=int, default=120)
    ap.add_argument("--show", type=int, default=40)
    ap.add_argument("--keep-scratch", action="store_true")
    args = ap.parse_args()
    run = Run(args, args.label or args.phase)
    try:
        run.start_server()
        PHASES[args.phase](run)
    finally:
        run.close()
    print("done", run.out)


if __name__ == "__main__":
    main()
