"""Shared pieces of the benchmark tools: statistics, the result schema, system sampling.

Standard library only; psutil is used for process figures when it is installed (set BENCH_NO_PSUTIL=1 to force the
/proc path). Linux only. See tools/bench/README.md.
"""
import json
import math
import os
import re
import time
from pathlib import Path

SCHEMA = "pzr-bench-result/1"
CLK_TCK = os.sysconf("SC_CLK_TCK")
PAGE_KB = os.sysconf("SC_PAGE_SIZE") // 1024

try:
    if os.environ.get("BENCH_NO_PSUTIL"):
        raise ImportError
    import psutil  # type: ignore
except ImportError:
    psutil = None


# ---------------------------------------------------------------- statistics

def percentile(values, p):
    """Percentile p (0..100) of a list, linear interpolation between closest ranks (numpy's default)."""
    if not values:
        return None
    s = sorted(values)
    if len(s) == 1:
        return float(s[0])
    pos = (len(s) - 1) * p / 100.0
    lo, hi = math.floor(pos), math.ceil(pos)
    return float(s[lo] + (s[hi] - s[lo]) * (pos - lo))


def summarize(values):
    """n, mean, stdev, min, median, p95, p99, p99.9 and max of a list of numbers (None when empty)."""
    if not values:
        return {"n": 0}
    n = len(values)
    mean = sum(values) / n
    var = sum((v - mean) ** 2 for v in values) / (n - 1) if n > 1 else 0.0
    return {"n": n, "mean": mean, "stdev": math.sqrt(var), "min": float(min(values)),
            "median": percentile(values, 50), "p95": percentile(values, 95), "p99": percentile(values, 99),
            "p999": percentile(values, 99.9), "max": float(max(values))}


def across_runs(values):
    """The run-count line of a report: n, median, min, max and p95 of one per-run value over the runs."""
    vals = [v for v in values if v is not None]
    if not vals:
        return {"n": 0}
    return {"n": len(vals), "median": percentile(vals, 50), "min": float(min(vals)),
            "max": float(max(vals)), "p95": percentile(vals, 95)}


# ---------------------------------------------------------------- cpu lists

def parse_cpus(text):
    """'8-11,24-27' -> [8, 9, 10, 11, 24, 25, 26, 27]."""
    out = []
    for part in text.split(","):
        part = part.strip()
        if not part:
            continue
        if "-" in part:
            a, b = part.split("-")
            out.extend(range(int(a), int(b) + 1))
        else:
            out.append(int(part))
    return sorted(set(out))


def format_cpus(cpus):
    """[8, 9, 10, 24] -> '8-10,24'."""
    cpus = sorted(cpus)
    parts, i = [], 0
    while i < len(cpus):
        j = i
        while j + 1 < len(cpus) and cpus[j + 1] == cpus[j] + 1:
            j += 1
        parts.append(str(cpus[i]) if i == j else f"{cpus[i]}-{cpus[j]}")
        i = j + 1
    return ",".join(parts)


# ---------------------------------------------------------------- /proc readers

def read_cpu_jiffies():
    """{cpu number: (busy jiffies, idle jiffies incl. iowait)} and the total over all cpus, from /proc/stat."""
    per, total = {}, [0, 0]
    for line in Path("/proc/stat").read_text().splitlines():
        if not line.startswith("cpu"):
            continue
        name, *rest = line.split()
        v = [int(x) for x in rest]
        idle = v[3] + (v[4] if len(v) > 4 else 0)
        busy = sum(v[:8]) - idle if len(v) >= 8 else sum(v) - idle
        if name == "cpu":
            total = [busy, idle]
        else:
            per[int(name[3:])] = (busy, idle)
    return per, tuple(total)


def idle_percent(before, after, cpus=None):
    """Idle share (0..100) between two read_cpu_jiffies()[0] snapshots, over the given cpus (default all)."""
    cpus = list(cpus) if cpus is not None else list(after)
    busy = sum(after[c][0] - before[c][0] for c in cpus)
    idle = sum(after[c][1] - before[c][1] for c in cpus)
    return 100.0 * idle / (busy + idle) if busy + idle else None


def busy_cpus_equivalent(before, after, cpus, seconds):
    """Busy time of the given cpus between two snapshots, in cpus (1.0 = one cpu busy the whole time)."""
    busy = sum(after[c][0] - before[c][0] for c in cpus)
    return busy / CLK_TCK / seconds if seconds > 0 else 0.0


def read_loadavg():
    return [float(x) for x in Path("/proc/loadavg").read_text().split()[:3]]


def _stat_fields(path):
    """Fields of /proc/<pid>/stat after the command name (index 0 is the state), or None if gone."""
    try:
        text = Path(path).read_text()
    except OSError:
        return None
    return text[text.rfind(")") + 2:].split()


def process_jiffies(pid):
    f = _stat_fields(f"/proc/{pid}/stat")
    return int(f[11]) + int(f[12]) if f else None  # utime + stime (fields 14, 15 of the full line)


def process_nice(pid):
    f = _stat_fields(f"/proc/{pid}/stat")
    return int(f[16]) if f else None


def process_comm(pid):
    try:
        return Path(f"/proc/{pid}/comm").read_text().strip()
    except OSError:
        return None


def process_cmdline(pid):
    try:
        return Path(f"/proc/{pid}/cmdline").read_bytes().replace(b"\0", b" ").decode(errors="replace").strip()
    except OSError:
        return ""


def all_pids():
    return [int(p) for p in os.listdir("/proc") if p.isdigit()]


def parent_map():
    """{pid: ppid} for every live process."""
    out = {}
    for pid in all_pids():
        f = _stat_fields(f"/proc/{pid}/stat")
        if f:
            out[pid] = int(f[1])
    return out


def descendants(root_pid):
    """root_pid and every live descendant."""
    if psutil is not None:
        try:
            p = psutil.Process(root_pid)
            return [root_pid] + [c.pid for c in p.children(recursive=True)]
        except psutil.Error:
            return []
    ppid = parent_map()
    if root_pid not in ppid:
        return []
    kids = {}
    for pid, par in ppid.items():
        kids.setdefault(par, []).append(pid)
    out, todo = [], [root_pid]
    while todo:
        cur = todo.pop()
        out.append(cur)
        todo.extend(kids.get(cur, []))
    return out


def tree_figures(pids):
    """Summed cpu seconds, resident set (kB) and thread count of the given processes."""
    cpu, rss, threads = 0.0, 0, 0
    for pid in pids:
        if psutil is not None:
            try:
                p = psutil.Process(pid)
                t = p.cpu_times()
                cpu += t.user + t.system
                rss += p.memory_info().rss // 1024
                threads += p.num_threads()
            except psutil.Error:
                pass
            continue
        j = process_jiffies(pid)
        if j is None:
            continue
        cpu += j / CLK_TCK
        f = _stat_fields(f"/proc/{pid}/stat")
        threads += int(f[17])
        rss += int(f[21]) * PAGE_KB
    return cpu, rss, threads


def peak_rss_kb(pids):
    """Summed high-water resident size (VmHWM) of the processes, in kB."""
    total = 0
    for pid in pids:
        try:
            m = re.search(r"VmHWM:\s+(\d+) kB", Path(f"/proc/{pid}/status").read_text())
        except OSError:
            continue
        total += int(m.group(1)) if m else 0
    return total


def thread_cpu_s(pid):
    """{tid: (thread name, cpu seconds)} for one process. Uses the scheduler's nanosecond run time
    (/proc/<pid>/task/<tid>/schedstat) when the kernel has it, else the 10 ms clock-tick counters."""
    out = {}
    try:
        tids = os.listdir(f"/proc/{pid}/task")
    except OSError:
        return out
    for tid in tids:
        try:
            seconds = int(Path(f"/proc/{pid}/task/{tid}/schedstat").read_text().split()[0]) / 1e9
        except (OSError, ValueError, IndexError):
            f = _stat_fields(f"/proc/{pid}/task/{tid}/stat")
            if not f:
                continue
            seconds = (int(f[11]) + int(f[12])) / CLK_TCK
        out[int(tid)] = (process_comm_thread(pid, tid), seconds)
    return out


def process_comm_thread(pid, tid):
    try:
        return Path(f"/proc/{pid}/task/{tid}/comm").read_text().strip()
    except OSError:
        return "?"


def allowed_cpus(pid):
    try:
        m = re.search(r"Cpus_allowed_list:\s+(\S+)", Path(f"/proc/{pid}/status").read_text())
    except OSError:
        return None
    return m.group(1) if m else None


def process_snapshot(exclude):
    """{pid: (comm, nice, cpu jiffies)} for every process except the excluded pids."""
    out = {}
    for pid in all_pids():
        if pid in exclude:
            continue
        f = _stat_fields(f"/proc/{pid}/stat")
        if f:
            out[pid] = (process_comm(pid) or "?", int(f[16]), int(f[11]) + int(f[12]))
    return out


def background_load(before, after, seconds, top=8):
    """What else used the cpu between two process_snapshot()s: groups by command name, busiest first.
    Each entry: comm, processes seen, nice values, cpus used (cpu-seconds / wall seconds)."""
    groups = {}
    for pid, (comm, nice, jiff) in after.items():
        base = before.get(pid)
        used = (jiff - base[2]) if base and base[0] == comm else 0
        g = groups.setdefault(comm, {"comm": comm, "processes": 0, "nice": set(), "jiffies": 0})
        g["processes"] += 1
        g["nice"].add(nice)
        g["jiffies"] += max(used, 0)
    rows = [{"comm": g["comm"], "processes": g["processes"], "nice": sorted(g["nice"]),
             "cpus_used": round(g["jiffies"] / CLK_TCK / seconds, 3)} for g in groups.values()]
    rows = [r for r in rows if r["cpus_used"] > 0.01]
    rows.sort(key=lambda r: -r["cpus_used"])
    return rows[:top]


GAME_MARKERS = ("zombie/network/GameServer", "zombie.network.GameServer", "projectzomboid.jar", "ProjectZomboid64")


def foreign_game_processes(own_pids):
    """Game processes (dedicated servers and clients) that are not part of our run: [{pid, nice, kind, cmd}]."""
    found = []
    for pid in all_pids():
        if pid in own_pids:
            continue
        cmd = process_cmdline(pid)
        if not cmd or not any(m in cmd for m in GAME_MARKERS):
            continue
        if not os.path.basename(cmd.split(" ")[0]) in ("java", "ProjectZomboid64", "bash", "sh"):
            continue
        comm = process_comm(pid)
        if comm not in ("java", "ProjectZomboid64"):
            continue
        kind = "server" if "GameServer" in cmd else "client-or-other"
        found.append({"pid": pid, "nice": process_nice(pid), "kind": kind, "cmd": cmd[:100]})
    return found


# ---------------------------------------------------------------- result files

def load_results(paths):
    """Result dicts from files and directories (directories are searched recursively for *.json, except
    'discarded' folders). Files that are not pzr-bench results are skipped."""
    files = []
    for p in map(Path, paths):
        if p.is_dir():
            files += sorted(f for f in p.rglob("*.json") if "discarded" not in f.parts)
        else:
            files.append(p)
    out = []
    for f in files:
        try:
            d = json.loads(f.read_text())
        except (OSError, ValueError):
            continue
        if isinstance(d, dict) and d.get("schema") == SCHEMA:
            d["_file"] = str(f)
            out.append(d)
    return out


def run_metrics(result):
    """The per-run figures that reports and the comparison use, from a result's series or its summary block.
    Names: tick_ms (cost of one tick, from ticks.work_ms), tick_cost_1s_ms (mean cost per tick over each window of
    about one second, from ticks.window_cost_ms) and tick_interval_ms (time between tick starts), each with
    p50/p95/p99/p999/max; cpu_ms_per_tick; rss_mb_peak."""
    ticks = result.get("ticks", {})
    proc = result.get("process", {})
    out = {}
    for key, series in (("tick_ms", ticks.get("work_ms")), ("tick_cost_1s_ms", ticks.get("window_cost_ms")),
                        ("tick_interval_ms", ticks.get("interval_ms"))):
        if series:
            s = summarize(series)
            out[key] = {"p50": s["median"], "mean": s["mean"], "p95": s["p95"], "p99": s["p99"],
                        "p999": s["p999"], "max": s["max"], "n": s["n"]}
    out["cpu_ms_per_tick"] = proc.get("cpu_ms_per_tick")
    peak = proc.get("rss_kb_peak")
    out["rss_mb_peak"] = peak / 1024.0 if peak is not None else None
    return out


def now_ms():
    return int(time.time() * 1000)


# ---------------------------------------------------------------- aggregation over runs

METRIC_PATHS = [
    ("tick_ms.p50", "tick cost p50 (ms)"), ("tick_ms.p95", "tick cost p95 (ms)"),
    ("tick_ms.p99", "tick cost p99 (ms)"), ("tick_ms.p999", "tick cost p99.9 (ms)"),
    ("tick_cost_1s_ms.p50", "tick cost, 1 s windows p50 (ms)"), ("tick_cost_1s_ms.p95", "tick cost, 1 s windows p95 (ms)"),
    ("tick_cost_1s_ms.max", "tick cost, 1 s windows max (ms)"),
    ("tick_interval_ms.p50", "tick interval p50 (ms)"), ("tick_interval_ms.p99", "tick interval p99 (ms)"),
    ("tick_interval_ms.p999", "tick interval p99.9 (ms)"), ("tick_interval_ms.max", "tick interval max (ms)"),
    ("cpu_ms_per_tick", "process cpu per tick (ms)"), ("game_thread_ms_per_tick", "game thread cpu per tick (ms)"),
    ("rss_mb_peak", "peak resident memory (MB)"),
]


def metric_value(result, path):
    """One per-run figure by dotted name ('tick_ms.p99', 'cpu_ms_per_tick'), or None when the run has none."""
    m = run_metrics(result)
    m["game_thread_ms_per_tick"] = result.get("process", {}).get("game_thread_ms_per_tick")
    cur = m
    for part in path.split("."):
        if not isinstance(cur, dict) or part not in cur:
            return None
        cur = cur[part]
    return cur


def group_results(results, include_unclean=False):
    """{(scenario, condition): [results]} of the valid runs (and only the clean ones unless asked otherwise).
    Quiet and loaded runs are never merged: the condition is part of the key."""
    groups = {}
    for r in results:
        if not r.get("valid"):
            continue
        if not include_unclean and not r.get("clean"):
            continue
        groups.setdefault((r["scenario"], r["condition"]), []).append(r)
    return groups


def core_siblings(cpu):
    """The logical cpus that share a physical core with this one (including itself)."""
    try:
        return parse_cpus(Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings_list").read_text().strip())
    except OSError:
        return [cpu]


def quietest_cores(count, seconds=3.0):
    """Logical cpus of the `count` physical cores that were least busy over a short sample (both threads of each)."""
    before, _ = read_cpu_jiffies()
    time.sleep(seconds)
    after, _ = read_cpu_jiffies()
    cores = {}
    for cpu in after:
        cores.setdefault(tuple(core_siblings(cpu)), 0.0)
        cores[tuple(core_siblings(cpu))] += (after[cpu][0] - before[cpu][0])
    best = sorted(cores.items(), key=lambda kv: (kv[1], kv[0]))[:count]
    return sorted(c for sibs, _ in best for c in sibs)


def pooled_series(runs, name):
    """All values of a tick series (ticks.<name>) over the runs, concatenated."""
    out = []
    for r in runs:
        out.extend(r.get("ticks", {}).get(name) or [])
    return out


def aggregate(runs):
    """Report block for the runs of one scenario and condition: run count, across-run statistics of every
    per-run metric, and the tick series pooled over all runs (so the tail has enough samples)."""
    block = {"runs": len(runs), "metrics": {}, "pooled": {}}
    for path, _ in METRIC_PATHS:
        stats = across_runs([metric_value(r, path) for r in runs])
        if stats["n"]:
            block["metrics"][path] = stats
    for name in ("work_ms", "interval_ms"):
        pooled = pooled_series(runs, name)
        if pooled:
            block["pooled"][name] = summarize(pooled)
    return block
