"""Shared reader of the unit-test oracle outputs (task UNIT-TESTS): turns the rows the shared Lua body (tests/oracle/ui/unit_tests/unit_tests_body.lua)
wrote on either side (the stock through the probe mod, ours through ut_driver.lua) and the client log into one results.json:

  {"side": "stock"|"ours", "tests": {name: {"result": pass|fail|hang|untested|..., "label": text of the window's label, "ms": N, "lua_errors": [...],
   "log_errors": [error lines of the client log between this test's marker and the next]}}, "order": [...], "all": {name: result},
   "console": {name: {...}}, "window": {...facts...}, "blocked": reason|None, "complete": bool}

Standard library only.
"""
import json
import re
from pathlib import Path

RESULT_WORDS = ("pass", "fail", "hang", "untested", "started", "other")
ERROR_LINE = re.compile(r"(^|\s)(ERROR|Exception|stack trace|attempted index|__index|function:|Callframe|java\.lang\.|LuaError)")
LOG_ERROR_CAP = 12
ERROR_TEXT_CAP = 240


def read_rows(path):
    rows = []
    for line in Path(path).read_text(errors="replace").splitlines():
        try:
            rows.append(json.loads(line))
        except ValueError:
            continue
    return rows


def probe_rows(rows):
    """[(tag, d)] of the probe rows, in file order (the stock mod writes kind probe; ours the same)."""
    return [(r["tag"], r.get("d")) for r in rows if r.get("kind") == "probe" and "tag" in r]


NOISE = ("dumping Lua stack trace", "-----", "STACK TRACE", "flushErrorMessage")
WANTED = re.compile(r"Couldn't find|attempted index|NullPointer|Exception|Object tried to call nil|Lua fail|ERROR: Lua|java\.lang\.|bad argument|stack overflow")


def log_errors_by_test(log_path):
    """The error-looking lines of the client log, grouped under the last `TEST: name` marker the shipped runner printed before them (stack frames and rules left out)."""
    out, current = {}, None
    if not Path(log_path).exists():
        return out
    for line in Path(log_path).read_text(errors="replace").splitlines():
        m = re.search(r"TEST: ([a-z0-9_]+)\s*$", line)
        if m:
            current = m.group(1)
            out.setdefault(current, [])
            continue
        if current and WANTED.search(line) and not any(n in line for n in NOISE) and not line.startswith("\tse.krka"):
            text = re.sub(r"^(ERROR|LOG|WARN)\s*: \w+\s+f:\d+( at \S+)?\s*>?\s*", "", line.strip())
            if len(out[current]) < LOG_ERROR_CAP and text not in out[current]:
                out[current].append(text[:ERROR_TEXT_CAP])
    return out


ENGINE_ERROR = re.compile(r"the Lua raised an error in (\w+): (.*)")


def engine_error_lines(log_path):
    """Our client's own report lines of Lua errors (`the Lua raised an error in EVENT: message [trace]`), message only, in order, equal lines once with a count."""
    seen, out = {}, []
    if not Path(log_path).exists():
        return out
    for line in Path(log_path).read_text(errors="replace").splitlines():
        m = ENGINE_ERROR.search(line)
        if m:
            text = f"{m.group(1)}: {m.group(2).split(' [')[0][:ERROR_TEXT_CAP]}"
            if text in seen:
                out[seen[text]]["count"] += 1
            else:
                seen[text] = len(out)
                out.append({"text": text, "count": 1})
    return out


def build(side, rows, log_path):
    tests, order, all_pass, console = {}, [], {}, {}
    facts, blocked, complete = {}, None, False
    for tag, d in probe_rows(rows):
        if tag == "tests":
            order = list(d)
        elif tag == "test_result":
            tests[d["name"]] = {"result": d["result"], "label": d.get("label", ""), "ms": d.get("ms"), "lua_errors": d.get("lua_errors", []),
                                "run_error": d.get("run_error"), "hang_why": d.get("hang_why", "")}
        elif tag == "all_result":
            all_pass[d["name"]] = d["result"]
        elif tag == "console_result":
            console[d["name"]] = {k: d.get(k) for k in ("result", "error", "printed", "lua_errors")}
        elif tag in ("debug_menu", "debug_menu_dev_buttons", "categories", "field", "world", "single_summary", "all_summary", "all_lua_errors", "player_dead", "all_hang", "shims", "break_on_error", "field"):
            facts[tag] = d
        elif tag == "blocked":
            blocked = d.get("reason")
        elif tag == "error":
            blocked = "script error: " + str(d.get("message"))[:300]
    for row in tests.values():
        # Our engine does not call the error hook the window listens to, so a test whose set-up raised an error can read "Success": the error text caught by the body overrides the label.
        if row["result"] == "pass" and row.get("run_error"):
            row["window_said"], row["result"] = "pass", "fail"
    complete = any(r.get("kind") == "end" for r in rows) or any(t == "end" for t, _ in probe_rows(rows))
    by_log = log_errors_by_test(log_path)
    engine_errors = engine_error_lines(log_path)
    for name, row in tests.items():
        row["log_errors"] = by_log.get(name, [])
    return {"side": side, "tests": tests, "order": order, "all": all_pass, "console": console, "window": facts, "blocked": blocked, "complete": complete, "engine_errors": engine_errors}


def load(path):
    return json.loads(Path(path).read_text())


def reparse(folder, side):
    """Builds results.json of a run folder again from its mod_output.jsonl and client.log (after a change of the parser); keeps the `run` block."""
    folder = Path(folder)
    old = json.loads((folder / "results.json").read_text()) if (folder / "results.json").exists() else {}
    data = build(side, read_rows(folder / "mod_output.jsonl"), folder / "client.log")
    data["run"] = old.get("run", {})
    (folder / "results.json").write_text(json.dumps(data, indent=1) + "\n")
    return data


if __name__ == "__main__":
    import sys
    if len(sys.argv) == 4 and sys.argv[1] == "reparse":
        reparse(sys.argv[2], sys.argv[3])
    else:
        print("usage: results.py reparse RUN_DIR stock|ours")
