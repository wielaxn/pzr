#!/usr/bin/env python3
"""Server persistence measurements on the stock dedicated server (spec writer research for spec/protocol/server-persistence.md).

    python3 tools/oracle/mp_persist.py [--port 27730]

Run 1: a bot logs in, walks, a zombie and a world item are made, `save` is typed on the console, the server is told `quit`; the scratch
cache directory is listed (every file with size) before and after. Run 2 on the same directory: the bot logs in again; where does it
appear, what did the server keep (position, inventory, world time, the zombie, the ini and sandbox files rewritten). Results:
.local/golden/multiplayer/persistence/<run id>.json. Never touches ~/Zomboid.
"""
import argparse
import json
import os
import shutil
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
from mp_run import MpRun  # noqa: E402


def tree(root, skip=("Lua/pzr_own_out.txt",)):
    out = {}
    for dp, dn, fn in os.walk(root):
        for f in fn:
            p = Path(dp) / f
            rel = str(p.relative_to(root))
            if rel.startswith(("mods/", "Logs/")) and not rel.endswith((".log", ".txt")):
                continue
            out[rel] = p.stat().st_size
    return out


def summarize(files):
    groups = {}
    for rel, size in files.items():
        top = rel.split("/")[0]
        g = groups.setdefault(top, {"files": 0, "bytes": 0, "examples": []})
        g["files"] += 1
        g["bytes"] += size
        if len(g["examples"]) < 12:
            g["examples"].append(rel)
    return groups


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=27730)
    a = ap.parse_args()
    out = {}
    with MpRun(a.port, keep_scratch=True) as run:
        cache = run.cache
        out["run_id"] = run.run_id
        out["files_at_start"] = summarize(tree(cache))
        bot = run.bot("ann")
        out["spawn"] = (bot.x, bot.y)
        bot.walk_to_and_wait(bot.x + 6, bot.y)
        run.lua("local p = getOnlinePlayers():get(0) p:getInventory():AddItem('Base.Axe') emit('gave')")
        run.lua("addZombiesInOutfit(10648,9400,0,1,'Generic01',0,false,false,false,false,false,false,1.0) emit('z')")
        out["time_before"] = run.lua("local t=getGameTime() emit(string.format('day=%d month=%d hour=%.3f year=%d', t:getDay(), t:getMonth(), t:getTimeOfDay(), t:getYear()))")
        out["console_save"] = run.console("save", wait=8)
        out["files_after_save"] = summarize(tree(cache))
        pos = (round(bot.x, 2), round(bot.y, 2))
        out["pos_before_quit"] = pos
        bot.close()
        time.sleep(4)
        out["console_quit_logs"] = run.console("quit", wait=15)
        time.sleep(10)
        out["files_after_quit"] = summarize(tree(cache))
        out["file_list"] = tree(cache)
    run2 = None
    # second start on the same directory
    from mp_run import MpRun as M2
    class Again(M2):
        def start_server(self):
            self.cache = cache
            raise SystemExit("see tools/oracle/mp_persist.py: restart is run with start_existing()")
    out["note"] = "restart phase: run with --restart <cachedir> (not implemented in this first version)"
    d = ROOT / ".local" / "golden" / "multiplayer" / "persistence"
    d.mkdir(parents=True, exist_ok=True)
    (d / f"{out['run_id']}.json").write_text(json.dumps(out, indent=1))
    print(json.dumps({k: v for k, v in out.items() if k != "file_list"}, indent=1)[:6000])
    print("cache kept at", cache)


if __name__ == "__main__":
    main()
