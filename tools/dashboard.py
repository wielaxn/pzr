#!/usr/bin/env python3
"""Parity dashboard: one self-contained HTML page about the state of the project.

    python3 tools/dashboard.py                      write .local/reports/dashboard.html and print its path
    python3 tools/dashboard.py --serve [--port N]   serve it on 127.0.0.1 only (default port 8765), regenerated on every
                                                    load; .local/reports/ is served beside it so imgdiff links work
    python3 tools/dashboard.py --self-test

Sections, all read from the working tree and nothing else (no game client, no server, no network):
  ledger     spec/ledger/*.tsv: counts per area and status, and a table you can filter by text, area, status, tier, origin
  harnesses  tools/parity/*/scenario.toml joined with the parity runner's state (.local/parity-runner/new/state.json: last
             result, pass cache record) and the runner's own `status` verdict (up to date, stale and why, blocked)
  roadmap    docs/plans/roadmap.md: the milestone table and every step with its status, per phase
  imgdiff    the newest reports under .local/reports/imgdiff/ (verdict.json read, report.html linked)
  crates     the members of crates/Cargo.toml by layout group (core, libs, plugins/{core,simulation,runtime}, apps): package name, Rust files and lines (src, examples, tests, benches)
  processes  game, gamescope, Xvfb or Xwayland processes and the project's tools that run now; one whose scratch folder
             has no running tool is marked ORPHAN, one older than --stale-hours is marked OLD; the lock files under
             .local/ with their holders. A lock file that names a dead pid is shown as a warning at the top.
The page has light and dark themes (system setting) and no external requests. `--no-status` skips the runner call.
Standard library only; every external command (`ps`, the runner) has a time limit.
"""
import argparse
import datetime
import http.server
import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import dashboard_page  # noqa: E402

REPO = Path(__file__).resolve().parent.parent
LOCAL = REPO / ".local"
REPORTS = LOCAL / "reports"
OUTPUT = REPORTS / "dashboard.html"
LEDGER_DIR = REPO / "spec" / "ledger"
HARNESS_DIR = REPO / "tools" / "parity"
ROADMAP = REPO / "docs" / "plans" / "roadmap.md"
CRATES_DIR = REPO / "crates"
RUNNER_STATE = LOCAL / "parity-runner" / "new" / "state.json"
COMMAND_TIMEOUT_S = 120
PS_TIMEOUT_S = 15
RECENT_REPORTS = 25
DEFAULT_PORT = 8765
DEFAULT_STALE_HOURS = 3.0
LEDGER_STATUS_ORDER = ["unspecified", "specified", "implemented", "verified"]
ROADMAP_STATUS_WORDS = ("todo", "in progress", "blocked", "done", "dropped", "paused")
GAME_PROCESS = re.compile(r"^(\S*/)?(java|ProjectZomboid\d*)\b.*(zombie/\S*(GameServer|MainScreenState)|projectzomboid\.jar)|^(\S*/)?ProjectZomboid\d*\b")
DISPLAY_PROCESS = re.compile(r"^(\S*/)?(gamescope\w*|Xvfb|Xwayland)$")
PROJECT_TOOL = re.compile(r"^(\S*/)?python[\d.]*\s.*(tools/(oracle|protocol|parity|dashboard|imgdiff)|parity\.py|screens\.py|capture\.py)")
SCRATCH_DIR = re.compile(r"\.local/scratch/([\w.-]+)")
LOCK_TEXT_LIMIT = 200
LOCK_FILES = ("*.lock", "*/*.lock")


# ---------------------------------------------------------------- small helpers

def read_text(path):
    try:
        return Path(path).read_text(errors="replace")
    except OSError:
        return ""


def run_command(argv, timeout_s):
    """(exit status, stdout). A missing program or a timeout gives (-1, "")."""
    try:
        done = subprocess.run(argv, cwd=REPO, capture_output=True, text=True, timeout=timeout_s, stdin=subprocess.DEVNULL)
    except (OSError, subprocess.TimeoutExpired):
        return -1, ""
    return done.returncode, done.stdout


def pid_alive(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    return True


# ---------------------------------------------------------------- ledger

def read_ledger(directory):
    """Every ledger row as a dict, from the tsv files of the directory (the first line of each is the header)."""
    rows = []
    for path in sorted(Path(directory).glob("*.tsv")):
        lines = read_text(path).splitlines()
        if not lines:
            continue
        header = lines[0].split("\t")
        for line in lines[1:]:
            if line.strip() and not line.startswith("#"):
                row = dict(zip(header, line.split("\t")))
                row["file"] = path.name
                rows.append(row)
    return rows


def ledger_counts(rows):
    """{area: {status: count}} with every status of LEDGER_STATUS_ORDER present and unknown ones appended."""
    counts = {}
    for row in rows:
        area = counts.setdefault(row.get("area", "?"), {})
        area[row.get("status", "?")] = area.get(row.get("status", "?"), 0) + 1
    return counts


# ---------------------------------------------------------------- harnesses

def read_harness_definitions(directory):
    """[{name, tier, spec, crates, oracle}] for each tools/parity/<name>/scenario.toml (broken files are reported)."""
    found = []
    for path in sorted(Path(directory).glob("*/scenario.toml")):
        try:
            data = tomllib.loads(read_text(path))
        except tomllib.TOMLDecodeError as error:
            found.append({"name": path.parent.name, "problem": str(error)})
            continue
        head, runner = data.get("harness", {}), data.get("runner", {})
        found.append({"name": head.get("name", path.parent.name), "tier": head.get("tier", ""), "spec": head.get("spec", ""),
                      "crates": runner.get("crates", []), "oracle": (data.get("oracle") or {}).get("scenario", "")})
    return found


STATUS_LINE = re.compile(r"^(\S+)\s{2}(.*?)\s{2}\[(.*)\]$")


def parse_runner_status(text):
    """{name: state text} from the lines of `parity.py status` (`name  state  [last ...]`)."""
    states = {}
    for line in text.splitlines():
        match = STATUS_LINE.match(line.strip())
        if match:
            states[match[1]] = match[2]
    return states


def read_runner_state(path):
    try:
        return json.loads(read_text(path)).get("harnesses", {})
    except (json.JSONDecodeError, AttributeError):
        return {}


def harness_table(definitions, runner_state, statuses):
    rows = []
    for definition in definitions:
        entry = runner_state.get(definition["name"], {})
        last, passed = entry.get("last") or {}, entry.get("pass") or {}
        rows.append({**definition, "state": statuses.get(definition["name"], ""),
                     "result": last.get("result", ""), "at": last.get("at", ""), "elapsed_s": last.get("elapsed_s"),
                     "retried": bool(last.get("retried")), "golden": last.get("golden", ""), "log": last.get("log", ""),
                     "detail": last.get("detail", ""), "pass_at": passed.get("at", ""), "key": (passed.get("key") or "")[:10]})
    return rows


# ---------------------------------------------------------------- roadmap

TABLE_ROW = re.compile(r"^\|(.*)\|\s*$")


def split_cells(line):
    match = TABLE_ROW.match(line)
    return [cell.strip() for cell in match[1].split("|")] if match else []


def split_status(text):
    """('done', 'rest of the cell') from a status cell such as 'done 2026-11-03 (note)'."""
    lowered = text.lower()
    for word in ROADMAP_STATUS_WORDS:
        if lowered.startswith(word):
            return word, text[len(word):].strip()
    return text.split(" ")[0] if text else "", ""


def parse_roadmap(text):
    """{milestones: [{name, proof, steps}], phases: [{title, steps: [{id, title, status, note, done_when}]}], log_entries, last_log_date}."""
    milestones, phases, section, phase = [], [], "", None
    for line in text.splitlines():
        if line.startswith("## "):
            section, phase = line[3:].strip(), None
        elif line.startswith("### "):
            phase = {"title": line[4:].strip(), "steps": []}
            if section == "Steps":
                phases.append(phase)
        cells = split_cells(line)
        if not cells or set("".join(cells)) <= set("-: "):
            continue
        if section.startswith("Milestones") and len(cells) >= 3 and cells[0] != "Milestone":
            milestones.append({"name": cells[0], "proof": cells[1], "steps": cells[2]})
        elif section == "Steps" and phase is not None and len(cells) >= 3 and cells[0] != "Step":
            phase["steps"].append(step_from_cells(cells))
    log_dates = re.findall(r"^- (\d{4}-\d{2}-\d{2})", text.split("\n## Log", 1)[-1], re.M) if "\n## Log" in text else []
    return {"milestones": milestones, "phases": phases, "log_entries": len(log_dates),
            "last_log_date": max(log_dates) if log_dates else ""}


def step_from_cells(cells):
    identifier, _, title = cells[0].partition(" ")
    status, note = split_status(cells[1])
    return {"id": identifier, "title": title, "status": status, "note": note, "done_when": " | ".join(cells[2:])}


def roadmap_counts(roadmap):
    counts = {}
    for phase in roadmap["phases"]:
        for step in phase["steps"]:
            counts[step["status"]] = counts.get(step["status"], 0) + 1
    return counts


# ---------------------------------------------------------------- imgdiff reports

def recent_imgdiff_reports(root, limit=RECENT_REPORTS):
    """Newest first: [{id, pass, rmse, ssim, checks_failed, created, a, b, link}]. The link is relative to the reports root."""
    folders = [p for p in Path(root).glob("*/verdict.json")]
    folders.sort(key=lambda p: p.stat().st_mtime, reverse=True)
    reports = []
    for path in folders[:limit]:
        try:
            verdict = json.loads(read_text(path))
        except json.JSONDecodeError:
            continue
        metrics = verdict.get("metrics") or {}
        reports.append({"id": verdict.get("id", path.parent.name), "pass": verdict.get("pass"), "rmse": metrics.get("rmse_percent"),
                        "ssim": metrics.get("ssim"), "failed": [c["name"] for c in verdict.get("checks", []) if not c.get("pass")],
                        "created": verdict.get("created_utc", ""), "a": verdict.get("a", ""), "b": verdict.get("b", ""),
                        "link": f"imgdiff/{path.parent.name}/report.html"})
    return reports


# ---------------------------------------------------------------- crates

def count_lines(path):
    try:
        with open(path, "rb") as handle:
            return sum(1 for _ in handle)
    except OSError:
        return 0


# The groups of the workspace layout, in the order the dashboard lists them (docs/design/ecs.md section 12.2, crates/DIRECTORIES.md).
CRATE_GROUPS = ("core", "libs", "plugins/core", "plugins/simulation", "plugins/runtime", "apps")


def crate_group(member):
    """The layout group of a workspace member path: `plugins/<kind>` for plugins, the first folder otherwise."""
    parts = member.split("/")
    return "/".join(parts[:2]) if parts[0] == "plugins" and len(parts) > 2 else parts[0]


def crate_members(directory):
    """The member folders of the workspace manifest in `directory`, or every folder with a Cargo.toml when there is no workspace."""
    manifest = Path(directory) / "Cargo.toml"
    try:
        members = tomllib.loads(read_text(manifest)).get("workspace", {}).get("members", [])
    except (OSError, tomllib.TOMLDecodeError):
        members = []
    if members:
        return list(members)
    return sorted(p.name for p in Path(directory).iterdir() if (p / "Cargo.toml").is_file())


def crate_line_counts(directory):
    """[{dir, group, name, files, lines}] for each member of the workspace in `directory` (path from the manifest), Rust files only,
    `target/` skipped, ordered by layout group and then by path."""
    crates = []
    for member in crate_members(directory):
        folder = Path(directory) / member
        files = [f for f in folder.rglob("*.rs") if "target" not in f.relative_to(folder).parts]
        try:
            name = tomllib.loads(read_text(folder / "Cargo.toml")).get("package", {}).get("name", folder.name)
        except (OSError, tomllib.TOMLDecodeError):
            name = folder.name
        crates.append({"dir": member, "group": crate_group(member), "name": name, "files": len(files),
                       "lines": sum(count_lines(f) for f in files)})
    order = {group: index for index, group in enumerate(CRATE_GROUPS)}
    return sorted(crates, key=lambda c: (order.get(c["group"], len(order)), c["dir"]))


# ---------------------------------------------------------------- processes and locks

def parse_ps(text):
    """[{pid, ppid, age_s, args}] from `ps -eo pid=,ppid=,etimes=,args=` output."""
    processes = []
    for line in text.splitlines():
        parts = line.split(None, 3)
        if len(parts) == 4 and all(part.isdigit() for part in parts[:3]):
            processes.append({"pid": int(parts[0]), "ppid": int(parts[1]), "age_s": int(parts[2]), "args": parts[3]})
    return processes


def project_processes(processes, own_pids, repo=REPO):
    """The processes that belong to the project's runs, each with kind (game, display, tool) and scratch folder."""
    repo_text = str(repo)
    found = []
    for process in processes:
        args = process["args"]
        if process["pid"] in own_pids or args.startswith("ps ") or "dashboard.py" in args:
            continue
        mentions_project = repo_text in args or ".local/" in args
        if GAME_PROCESS.search(args) and mentions_project:
            kind = "game"
        elif DISPLAY_PROCESS.search(args.split(" ", 1)[0]) and mentions_project:
            kind = "display"
        elif PROJECT_TOOL.search(args):
            kind = "tool"
        else:
            continue
        scratch = SCRATCH_DIR.search(args)
        found.append({**process, "kind": kind, "scratch": scratch[1] if scratch else ""})
    return found


def has_tool_ancestor(process, parents, tool_pids):
    """True when a running project tool is among the process's ancestors (parent pid chain, from `ps`)."""
    seen, pid = set(), process["ppid"]
    while pid > 1 and pid not in seen:
        if pid in tool_pids:
            return True
        seen.add(pid)
        pid = parents.get(pid, 0)
    return False


def mark_stale(processes, stale_hours=DEFAULT_STALE_HOURS, all_processes=None):
    """Adds `flags` to each process: ORPHAN (game or display with no running project tool among its ancestors) and OLD.
    `all_processes` is the whole `ps` list, for the parent chain (default: just the given ones)."""
    parents = {p["pid"]: p["ppid"] for p in (all_processes or processes)}
    tool_pids = {p["pid"] for p in processes if p["kind"] == "tool"}
    for process in processes:
        flags = []
        if process["kind"] in ("game", "display") and not has_tool_ancestor(process, parents, tool_pids):
            flags.append("ORPHAN")
        if process["age_s"] > stale_hours * 3600:
            flags.append("OLD")
        process["flags"] = flags
    return processes


def flock_holders(lock_path):
    """Pids that hold a flock or POSIX lock on the file, from /proc/locks (empty when unreadable)."""
    try:
        stat = os.stat(lock_path)
    except OSError:
        return []
    wanted = f"{os.major(stat.st_dev):02x}:{os.minor(stat.st_dev):02x}:{stat.st_ino}"
    holders = []
    for line in read_text("/proc/locks").splitlines():
        parts = line.split()
        if len(parts) >= 6 and parts[5] == wanted and parts[3] != "->":
            holders.append(int(parts[4]))
    return sorted(set(holders))


def lock_report(path):
    """{path, text, text_pid, text_pid_alive, holders, warning} for one lock file."""
    text = read_text(path).strip()[:LOCK_TEXT_LIMIT]
    match = re.search(r"\bpid (\d+)", text)
    text_pid = int(match[1]) if match else None
    holders = flock_holders(path)
    alive = pid_alive(text_pid) if text_pid else None
    warning = ""
    if text_pid and not alive:
        warning = f"names pid {text_pid}, which is dead"
        if holders:
            warning += f"; the lock is held by {', '.join(map(str, holders))}"
    return {"path": str(Path(path).relative_to(REPO)) if str(path).startswith(str(REPO)) else str(path), "text": text,
            "text_pid": text_pid, "text_pid_alive": alive, "holders": holders, "warning": warning}


def find_locks(local):
    paths = sorted({p for pattern in LOCK_FILES for p in Path(local).glob(pattern) if p.is_file() and p.name != "Cargo.lock"})
    return [lock_report(p) for p in paths]


# ---------------------------------------------------------------- gathering and rendering

def collect(use_status=True, stale_hours=DEFAULT_STALE_HOURS, repo=REPO):
    """Everything the page shows, as plain data (also written into the page as JSON for the table filters)."""
    rows = read_ledger(LEDGER_DIR)
    statuses = {}
    if use_status and (repo / "tools" / "parity.py").is_file():
        _, output = run_command([sys.executable, "tools/parity.py", "status"], COMMAND_TIMEOUT_S)
        statuses = parse_runner_status(output)
    _, ps_text = run_command(["ps", "-eo", "pid=,ppid=,etimes=,args="], PS_TIMEOUT_S)
    everything = parse_ps(ps_text)
    processes = mark_stale(project_processes(everything, {os.getpid(), os.getppid()}), stale_hours, everything)
    roadmap = parse_roadmap(read_text(ROADMAP))
    locks = find_locks(LOCAL)
    return {
        "generated": datetime.datetime.now().astimezone().isoformat(timespec="seconds"),
        "ledger": {"rows": rows, "counts": ledger_counts(rows), "status_order": LEDGER_STATUS_ORDER},
        "harnesses": harness_table(read_harness_definitions(HARNESS_DIR), read_runner_state(RUNNER_STATE), statuses),
        "runner_status_ran": bool(statuses),
        "roadmap": roadmap, "roadmap_counts": roadmap_counts(roadmap),
        "imgdiff": recent_imgdiff_reports(REPORTS / "imgdiff"),
        "crates": crate_line_counts(CRATES_DIR) if CRATES_DIR.is_dir() else [],
        "processes": processes, "locks": locks,
        "warnings": [f"{lock['path']}: {lock['warning']}" for lock in locks if lock["warning"]]
                    + [f"process {p['pid']} ({p['kind']}) is {' and '.join(p['flags'])}: {p['args'][:80]}"
                       for p in processes if "ORPHAN" in p["flags"]],
    }


def write_dashboard(path=OUTPUT, **options):
    data = collect(**options)
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    temporary = Path(str(path) + ".tmp")
    temporary.write_text(dashboard_page.render(data))
    os.replace(temporary, path)
    return data


class Handler(http.server.SimpleHTTPRequestHandler):
    """GET / regenerates and serves the dashboard; every other path is a file under .local/reports/ (GET and HEAD only)."""
    options = {}

    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(REPORTS), **kwargs)

    def do_GET(self):
        if self.path.split("?")[0] in ("/", "/dashboard.html"):
            write_dashboard(**self.options)
            self.path = "/dashboard.html"
        super().do_GET()

    def log_message(self, format, *args):  # quiet
        pass


def serve(port, seconds, options):
    Handler.options = options
    write_dashboard(**options)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", port), Handler)
    server.timeout = 1.0
    deadline = datetime.datetime.now() + datetime.timedelta(seconds=seconds) if seconds else None
    print(f"serving http://127.0.0.1:{port}/ (local only, Ctrl-C to stop{f', stops after {seconds} s' if seconds else ''})")
    try:
        while deadline is None or datetime.datetime.now() < deadline:
            server.handle_request()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()
    return 0


def main(argv=None):
    parser = argparse.ArgumentParser(description="Generate the project dashboard page; see the module docstring.")
    parser.add_argument("--serve", action="store_true", help="serve on 127.0.0.1 instead of only writing the file")
    parser.add_argument("--port", type=int, default=DEFAULT_PORT)
    parser.add_argument("--serve-seconds", type=float, default=0, help="stop serving after this long (default: until Ctrl-C)")
    parser.add_argument("--no-status", action="store_true", help="do not call `parity.py status`")
    parser.add_argument("--stale-hours", type=float, default=DEFAULT_STALE_HOURS)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        import dashboard_selftest
        return dashboard_selftest.run()
    options = {"use_status": not args.no_status, "stale_hours": args.stale_hours}
    if args.serve:
        return serve(args.port, args.serve_seconds, options)
    data = write_dashboard(**options)
    print(f"wrote {OUTPUT}")
    for warning in data["warnings"]:
        print(f"warning: {warning}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
