#!/usr/bin/env python3
"""Loads installed Steam Workshop mods on the stock dedicated server, one batch per server start (HB-06, step 6.4).

usage:
  mods_load.py batch --label L --ids id1,id2,... [--port P] [--timeout S] [--workshop DIR] [--out DIR]
  mods_load.py all   --size N [--only-file FILE] [--port P] ...      (batches of N ids from survey.tsv)

The Workshop folder is read only: the scratch cache folder gets a symlink to every mod folder (a symlink farm, nothing
is copied) so that `require` chains across Workshop items resolve; `Mods=` names only the batch. The oracle runner's
probe mod (`tools/oracle_mod`) and the `explore` scenario run tests/oracle/mods/probe_load.lua. Nothing is
written outside .local/. The game is the stock copy (.local/oracle-install); it does not touch ~/Zomboid. Standard library only.
Results: <out>/batches/<label>/{snapshots.jsonl,server.log,meta.json}.
"""
import argparse, csv, json, os, shutil, subprocess, sys, time, tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import run as oracle  # noqa: E402  (constants and helpers of the oracle runner)
guard = oracle.guard  # resource_guard: server slots, memory guard, bounded readers, kill-by-pid

DEFAULT_WORKSHOP = Path.home() / ".steam/steam/steamapps/workshop/content/108600"
DEFAULT_OUT = ROOT / ".local/golden/mods_load"
PROBE = ROOT / "tests/oracle/mods/probe_load.lua"


def farm_name(row, taken):
    name = row["folder"]
    if name in taken:
        name = f"{row['item']}__{row['folder']}"
    taken.add(name)
    return name


def build_farm(mods_dir, rows, workshop, copy_ids=()):
    """Symlinks every mod folder of the survey into mods_dir (a mod whose id is in copy_ids is copied instead, to test
    whether the link changes anything); returns {farm name: survey row}."""
    taken, farm = {"pzr_oracle"}, {}
    for row in rows:
        name = farm_name(row, taken)
        source = workshop / row["item"] / "mods" / row["folder"]
        if row["id"] in copy_ids:
            shutil.copytree(source, mods_dir / name)
        else:
            os.symlink(source, mods_dir / name)
        farm[name] = row
    return farm


def with_requirements(rows, ids):
    """The ids plus every id they require, directly or not, that the Workshop has (these folders are copied)."""
    by_id = {r["id"]: r for r in rows if r["id"]}
    out, todo = [], list(ids)
    while todo:
        i = todo.pop()
        if i in out or i not in by_id:
            continue
        out.append(i)
        todo += [x.strip() for x in by_id[i]["require"].split("|") if x.strip()]
    return out


def run_batch(args, rows, ids):
    """One batch behind the machine-wide server slot and memory guard (resource_guard)."""
    with guard.ServerSlot(role="mods_load.py", label=args.label):
        if DOG:
            DOG.set_deadline(args.timeout + oracle.HARD_TIMEOUT_EXTRA_S)
        return _run_batch(args, rows, ids)


DOG = None


def _run_batch(args, rows, ids):
    dropped = {i for i in args.drop_items.split(",") if i}
    rows = [r for r in rows if r["item"] not in dropped]
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    inst = Path(cfg["install"]["oracle"])
    run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    cache = Path(cfg["scratch"]["runs"]) / ("modsload-" + run_id)
    mod_id = oracle.MOD_ID
    for d in ("Server", "Lua", f"mods/{mod_id}/common/media", f"mods/{mod_id}/42/media"):
        (cache / d).mkdir(parents=True)
    for d in ("AnimSets", "actiongroups"):
        (cache / f"mods/{mod_id}/common/media/{d}").mkdir()
        (cache / f"mods/{mod_id}/42/media/{d}").mkdir()
    shutil.copytree(oracle.MOD_SRC, cache / f"mods/{mod_id}/42", dirs_exist_ok=True, ignore=shutil.ignore_patterns("client_mods"))
    farm = build_farm(cache / "mods", rows, args.workshop, with_requirements(rows, ids) + [i for i in args.copy_ids.split(",") if i])
    shutil.copy(PROBE, cache / "Lua" / "pzr_probe.lua")
    (cache / "Lua" / oracle.CFG_NAME).write_text("id=explore\nevery_ticks=300\nsamples=1\n")
    (cache / "Lua" / oracle.NAMES_NAME).write_text("")
    ini = oracle.INI.format(mods=";".join([mod_id] + ids), map="Muldraugh, KY", port=args.port, udp=args.port + 1)
    (cache / "Server" / f"{oracle.SERVER_NAME}.ini").write_text(ini)
    argv = ["bash", str(inst / "start-server.sh"), f"-cachedir={cache}", "-servername", oracle.SERVER_NAME,
            "-adminpassword", "pzr-oracle", "-nosteam"]
    log = open(cache / "server.log", "wb")
    t0 = time.time()
    proc = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    guard.register_server(proc)
    out = cache / "Lua" / oracle.OUT_NAME
    reason = "timeout"
    tail = guard.SnapshotTail(out)            # reads only the bytes that are new since the last look
    while time.time() - t0 < args.timeout:
        time.sleep(1)
        tail.poll()
        if tail.last_row is not None and tail.last_row.get("kind") == "end":
            reason = "end-marker"; break
        if proc.poll() is not None:
            reason = f"server-exited({proc.returncode})"; break
        if tail_bytes(cache / "server.log", 4000).find(b"Server Terminated") >= 0:
            reason = "server-terminated"; break
        if (cache / "server.log").stat().st_size > oracle.LOG_CAP_BYTES:
            reason = "log-cap"; break
    t_end = time.time()
    method = oracle.stop(proc, quit_wait=5 if reason == "server-terminated" else 60)
    log.close()
    got, bad = oracle.read_snapshots(out)
    dest = args.out / "batches" / args.label
    dest.mkdir(parents=True, exist_ok=True)
    guard.write_rows(dest / "snapshots.jsonl", got)
    if (cache / "server.log").stat().st_size > 2 * oracle.LOG_READ_BYTES:  # a runaway log is kept as head and tail only
        (dest / "server.log").write_text(oracle.read_log_capped(cache / "server.log"))
    else:
        shutil.copy(cache / "server.log", dest / "server.log")
    meta = {"label": args.label, "run_id": run_id, "ids": ids, "wait_result": reason, "stop_method": method,
            "exit_status": proc.returncode, "drop_items": sorted(dropped), "wall_s": round(t_end - t0, 1), "port": args.port,
            "farm": {k: {"item": v["item"], "folder": v["folder"]} for k, v in farm.items()},
            "rows": len(got), "snapshots_truncated": got.truncation, "started_utc": datetime.fromtimestamp(t0, timezone.utc).isoformat()}
    (dest / "meta.json").write_text(json.dumps(meta, indent=1) + "\n")
    shutil.rmtree(cache, ignore_errors=True)
    print(f"batch {args.label}: {reason} in {meta['wall_s']} s, {len(ids)} ids, {len(got)} rows -> {dest}", flush=True)
    return meta


def tail_bytes(path, count):
    """The last `count` bytes of a file (the whole file when it is shorter), without reading the rest."""
    with open(path, "rb") as f:
        f.seek(max(0, path.stat().st_size - count))
        return f.read()


def run_split(args, rows, ids, label):
    """Runs the batch; when the server did not reach the end marker, runs the two halves separately (down to single
    mods), so that one mod that kills the server is found and the others still get a result."""
    args.label = label
    meta = run_batch(args, rows, ids)
    if meta["wait_result"] != "end-marker" and len(ids) > 1:
        half = len(ids) // 2
        run_split(args, rows, ids[:half], label + "a")
        run_split(args, rows, ids[half:], label + "b")


def read_survey(out):
    with (out / "survey.tsv").open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def loadable_ids(rows):
    """Ids of mod folders that carry a valid id; the first folder of a repeated id only (duplicates run alone later)."""
    seen, ids = set(), []
    for r in rows:
        if r["id"] and r["id"] != "INVALID" and r["id"] not in seen:
            seen.add(r["id"]); ids.append(r["id"])
    return ids


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["batch", "all"])
    ap.add_argument("--label", default="test")
    ap.add_argument("--ids", default="")
    ap.add_argument("--size", type=int, default=20)
    ap.add_argument("--copy-ids", default="", help="ids whose folders are copied, not linked (link-versus-copy test)")
    ap.add_argument("--drop-items", default="", help="Workshop items left out of the farm (to test the second folder of a repeated id)")
    ap.add_argument("--first", type=int, default=0, help="all: first batch index to run")
    ap.add_argument("--last", type=int, default=10**6, help="all: last batch index to run")
    ap.add_argument("--port", type=int, default=16361)
    ap.add_argument("--timeout", type=int, default=240)
    ap.add_argument("--workshop", type=Path, default=DEFAULT_WORKSHOP)
    ap.add_argument("--out", type=Path, default=DEFAULT_OUT)
    args = ap.parse_args()
    global DOG
    DOG = guard.start_watchdog()
    rows = read_survey(args.out)
    if args.cmd == "batch":
        run_batch(args, rows, [i for i in args.ids.split(",") if i])
        return
    ids = loadable_ids(rows)
    for n in range(0, len(ids), args.size):
        index = n // args.size
        if not args.first <= index <= args.last:
            continue
        run_split(args, rows, ids[n:n + args.size], f"b{index:02d}")


if __name__ == "__main__":
    main()
