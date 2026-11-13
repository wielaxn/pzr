#!/usr/bin/env python3
"""Starts the stock dedicated server with chosen command-line arguments and records what it does (spec/ui/command-line.md).

    python3 tests/oracle/cli/server_run.py TAG [--marker REGEX] [--grace S] [--timeout S] [--jopt=-Dname=value ...] [--no-cachedir] -- ARG [ARG ...]

One stock server at a time, behind the resource guard (a slot and the memory check of tools/oracle/resource_guard.py), through the
install's own start script (`start-server.sh`), in a scratch folder, never the real ~/Zomboid. By default the cache folder is passed as
`-cachedir=<scratch>/cache`; `--no-cachedir` leaves it out and gives the JVM `-Duser.home=<scratch>/home`, which is how the stock's default
cache folder (`<home>/Zomboid`) is measured. The server makes no sound (no audio device is opened by a dedicated server).

The run ends when the marker line (default `Initialising Server Systems`, which the server prints once the options are loaded and the
account database is open) has been in the console for `--grace` seconds, or when the server exits by itself (the argument errors do), or
at the timeout. The server is stopped by SIGTERM to its process group, then SIGKILL.

Result in .local/cli/TAG/ (not committed): `argv.txt`, `stdout.txt` (what the process printed), `exit.txt` (the start script's exit code, how the
run ended, seconds), `files.tsv` (every file under the scratch folder with its size, not the world data), copies of `server-console.txt`
and the `Server/*.ini`, and `sockets.txt` (the UDP and TCP ports the server's java process had open when the run ended).
Research tool; nothing here is used by the engine. Standard library only.
"""
import argparse, os, re, shutil, signal, subprocess, sys, time, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import resource_guard as guard  # noqa: E402

WORK = ROOT / ".local" / "cli"
SCRATCH_PARENT = ROOT / ".local" / "scratch"
DEFAULT_MARKER = r"Initialising Server Systems"


def java_pid_of(proc):
    table = guard.process_table()
    for pid in guard.descendants(table, proc.pid):
        if table[pid]["comm"] == "java":
            return pid
    return None


def open_ports(pid):
    """`ss` rows of the sockets the process holds (a listening UDP socket shows the port the server chose)."""
    if pid is None:
        return "no java process\n"
    out = subprocess.run(["ss", "-H", "-lanup"], capture_output=True, text=True).stdout
    tag = f"pid={pid},"
    return "".join(line + "\n" for line in out.splitlines() if tag in line) or "no sockets\n"


def run(args):
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    inst = Path(cfg["install"]["oracle"])
    dest = WORK / args.tag
    shutil.rmtree(dest, ignore_errors=True)
    dest.mkdir(parents=True)
    scratch = SCRATCH_PARENT / f"cli-{args.tag}-{os.urandom(3).hex()}"
    cache, home = scratch / "cache", scratch / "home"
    home.mkdir(parents=True)
    argv = ["bash", str(inst / "start-server.sh")]
    if not args.no_cachedir:
        cache.mkdir(parents=True)
        argv.append(f"-cachedir={cache}")
    argv += [a.replace("@CACHE@", str(cache)).replace("@SCRATCH@", str(scratch)) for a in args.server_args]
    (dest / "argv.txt").write_text("\n".join(argv[2:]) + "\n")
    env = dict(os.environ)
    env.pop("JAVA_TOOL_OPTIONS", None)
    jopts = list(args.jopt)
    if args.no_cachedir:
        jopts.append(f"-Duser.home={home}")
    if jopts:
        env["JAVA_TOOL_OPTIONS"] = " ".join(j.replace("@SCRATCH@", str(scratch)) for j in jopts)
    marker = re.compile(args.marker)
    with guard.ServerSlot(role="cli", label=args.tag):
        log = open(dest / "stdout.txt", "wb")
        t0 = time.time()
        proc = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=log, stderr=subprocess.STDOUT, start_new_session=True, env=env, cwd=inst)
        guard.register_server(proc)
        ended, seen_at, java_pid, ports = "timeout", None, None, ""
        while time.time() - t0 < args.timeout:
            time.sleep(0.5)
            java_pid = java_pid or java_pid_of(proc)
            if proc.poll() is not None:
                ended = "exited"
                break
            text = (dest / "stdout.txt").read_text(errors="replace")
            if seen_at is None and marker.search(text):
                seen_at = time.time()
            if seen_at is not None and time.time() - seen_at >= args.grace:
                ended = "marker"
                ports = open_ports(java_pid)
                break
        if ended == "exited":
            code = proc.returncode
        else:
            os.killpg(proc.pid, signal.SIGTERM)
            try:
                code = proc.wait(25)
            except subprocess.TimeoutExpired:
                os.killpg(proc.pid, signal.SIGKILL)
                code = proc.wait(10)
        guard.forget_server(proc)
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        log.close()
    (dest / "exit.txt").write_text(f"script exit code {code}\nrun ended: {ended}\nseconds {time.time() - t0:.1f}\n")
    (dest / "sockets.txt").write_text(ports)
    rows = []
    for p in sorted(scratch.rglob("*")):
        if p.is_file() and not {"db", "Saves", "Multiplayer", "backups", "Lua"} & set(p.relative_to(scratch).parts[:3]):
            rows.append(f"{p.relative_to(scratch)}\t{p.stat().st_size}")
    (dest / "files.tsv").write_text("\n".join(rows) + "\n")
    for p in scratch.rglob("server-console.txt"):
        shutil.copy(p, dest / "server-console.txt")
    for p in scratch.rglob("coop-console.txt"):
        shutil.copy(p, dest / "coop-console.txt")
    for p in scratch.rglob("Server/*.ini"):
        shutil.copy(p, dest / p.name)
    print(f"{args.tag}: {ended}, exit {code}, {time.time() - t0:.0f}s; copied to {dest}")
    shutil.rmtree(scratch, ignore_errors=True)
    return 0


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("tag")
    ap.add_argument("--marker", default=DEFAULT_MARKER)
    ap.add_argument("--grace", type=float, default=2.0)
    ap.add_argument("--timeout", type=int, default=120)
    ap.add_argument("--jopt", action="append", default=[])
    ap.add_argument("--no-cachedir", action="store_true")
    ap.add_argument("server_args", nargs="*")
    return run(ap.parse_args(argv))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
