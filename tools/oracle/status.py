#!/usr/bin/env python3
"""What is using the machine: oracle servers, game clients and runners with memory and age, the server slots, free memory.

  python3 tools/oracle/status.py            # one listing
  python3 tools/oracle/status.py --json     # the same as JSON
  python3 tools/oracle/status.py --watch 5  # repeat every 5 s
  python3 tools/oracle/status.py --top 8    # also the 8 biggest other processes (default 5; 0 = none)

Read only: it never signals a process. Standard library only (reads /proc)."""
import argparse, json, os, re, sys, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import resource_guard as guard  # noqa: E402

RUNNER_SCRIPTS = re.compile(r"(tools/oracle/(run|sim|screens|mods_load|client_rates|luavm_compare)\.py|tools/protocol/(capture|bot)\.py|"
                            r"tools/bench/(bench|rates)\.py|tests/oracle/\S+\.py|tools/oracle/resource_guard\.py)")
CACHEDIR = re.compile(r"-cachedir=(\S+)")


def role_of(row):
    """server, client, runner or None for a process-table row."""
    cmd, comm = row["cmd"], row["comm"]
    if comm == "java" and "GameServer" in cmd:
        return "server"
    if comm == "java" or comm.startswith("ProjectZomboid"):
        return "client" if "GameServer" not in cmd and ("zombie" in cmd or comm.startswith("ProjectZomboid")) else None
    if comm in ("gamescope", "Xvfb", "Xwayland") and "pzr" in cmd.lower():
        return "display"
    if comm.startswith("python") and RUNNER_SCRIPTS.search(cmd):
        return "runner"
    return None


def label_of(row, table):
    found = CACHEDIR.search(row["cmd"])
    if not found:  # the java process has the cache dir on its own command line; a runner shows its script and first arguments
        words = row["cmd"].split()
        script = next((w for w in words if w.endswith(".py")), words[0] if words else "?")
        return " ".join([Path(script).name, *[w for w in words[words.index(script) + 1:][:4]]]) if script in words else row["cmd"][:60]
    return Path(found.group(1)).name


def listing(top=5):
    table = guard.process_table()
    me = os.getpid()
    rows = []
    for pid, row in table.items():
        role = role_of(row)
        if role and pid != me:
            rows.append({"role": role, "pid": pid, "rss_gb": round(row["rss_kb"] / 2**20, 2), "age_s": int(guard.process_age_s(row)),
                         "label": label_of(row, table)})
    order = {"server": 0, "client": 1, "display": 2, "runner": 3}
    rows.sort(key=lambda r: (order[r["role"]], -r["rss_gb"]))
    taken = {r["pid"] for r in rows}
    others = sorted(((row["rss_kb"], pid) for pid, row in table.items() if pid not in taken and pid != me), reverse=True)[:top]
    big = [{"pid": pid, "rss_gb": round(kb / 2**20, 2), "cmd": table[pid]["cmd"][:90] or table[pid]["comm"]} for kb, pid in others]
    unguarded = guard.unguarded_servers(table)
    slots = [{"slot": path.name, "holder": holder} for path, holder in guard.slot_state()]
    mem = {"available_gb": round(guard.available_gb(), 1), "total_gb": round(guard.total_gb(), 1)}
    return {"time": time.strftime("%H:%M:%S"), "load": [round(x, 1) for x in os.getloadavg()], "memory": mem,
            "limits": guard.settings(), "slots": slots, "servers_without_guard": unguarded, "processes": rows, "other_big": big}


def render(data):
    lines = [f"{data['time']}  load {' '.join(map(str, data['load']))}  memory available {data['memory']['available_gb']} of "
             f"{data['memory']['total_gb']} GB  (limits: {data['limits']['max_servers']} servers, wait for {data['limits']['min_free_gb']:g} GB free)"]
    for s in data["slots"]:
        holder = s["holder"]
        lines.append(f"  {s['slot']}: " + ("free" if holder is None else guard.describe_holder(holder)))
    lines.append(f"  {'role':8} {'pid':>8} {'GB':>6} {'age':>7}  what")
    for p in data["processes"]:
        age = f"{p['age_s'] // 60}m{p['age_s'] % 60:02d}s"
        lines.append(f"  {p['role']:8} {p['pid']:>8} {p['rss_gb']:>6.2f} {age:>7}  {p['label']}")
    servers = [p for p in data["processes"] if p["role"] == "server"]
    clients = [p for p in data["processes"] if p["role"] == "client"]
    lines.append(f"  servers started without the guard: {data['servers_without_guard']} (zrun.py, own_run.py, ... see tools/oracle/README.md)")
    lines.append(f"  servers {len(servers)} ({sum(p['rss_gb'] for p in servers):.1f} GB), clients {len(clients)} "
                 f"({sum(p['rss_gb'] for p in clients):.1f} GB)")
    if data["other_big"]:
        lines.append("  other big processes:")
        lines += [f"    {p['pid']:>8} {p['rss_gb']:>6.2f}  {p['cmd']}" for p in data["other_big"]]
    return "\n".join(lines)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--watch", type=float, default=0, metavar="S")
    ap.add_argument("--top", type=int, default=5)
    args = ap.parse_args()
    while True:
        data = listing(args.top)
        print(json.dumps(data, indent=1) if args.json else render(data), flush=True)
        if not args.watch:
            return 0
        time.sleep(args.watch)
        print()


if __name__ == "__main__":
    sys.exit(main())
