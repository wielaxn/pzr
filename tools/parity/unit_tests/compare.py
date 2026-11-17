#!/usr/bin/env python3
"""Compares the stock's and our results of the Unit Tests (task UNIT-TESTS) and regenerates the three pages that show them:

    python3 tools/parity/unit_tests/compare.py [--stock DIR] [--ours DIR]

Defaults: the folders named by `.local/golden/unit_tests/latest.json` (stock) and `.local/engine/unit_tests/latest.json` (ours). Writes
    docs/parity/unit-tests-status.md      counts (stock pass, ours pass, ours fail by cause, the failures by error text) and the per-test table
    docs/parity/stock-unit-tests.md       the inventory with the status columns
    spec/ledger/unit_tests.tsv            the ledger rows
A side with no results counts every test `untested`; a side whose window never opened says why. Standard library only.
"""
import argparse
import json
import re
import sys
from datetime import date
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import catalog  # noqa: E402
import inventory  # noqa: E402
import results as rs  # noqa: E402

ROOT = Path(__file__).resolve().parents[3]
STATUS_DOC = ROOT / "docs" / "parity" / "unit-tests-status.md"
POINTERS = {"stock": ROOT / ".local" / "golden" / "unit_tests" / "latest.json", "ours": ROOT / ".local" / "engine" / "unit_tests" / "latest.json",
            "shim": ROOT / ".local" / "engine" / "unit_tests" / "latest_shim.json"}
PASSING = ("pass",)
SIGNATURE_CAP = 90


def load_side(side, folder=None):
    """The results.json of a side, or None when there is none."""
    if folder is None:
        pointer = POINTERS[side]
        if not pointer.exists():
            return None
        folder = json.loads(pointer.read_text())["folder"]
    path = Path(folder) / "results.json"
    return rs.load(path) if path.exists() else None


def result_of(data, name, kind="window"):
    """pass | fail | hang | untested | missing | blocked: what the side's window said for the test."""
    if data is None:
        return "untested"
    table = data["tests"] if kind == "window" else {k: v for k, v in data["console"].items()}
    if name in table:
        return table[name]["result"]
    return "blocked" if data.get("blocked") else "untested"


def statuses(stock, ours):
    out = {}
    for name in catalog.TESTS:
        out[name] = (result_of(stock, name), result_of(ours, name))
    for name in catalog.CONSOLE_TESTS:
        out[name] = (result_of(stock, name, "console"), result_of(ours, name, "console"))
    return out


def statuses_from_latest():
    return statuses(load_side("stock"), load_side("ours"))


def signature(text):
    """An error line with its numbers, addresses and file positions taken out, so that equal causes group."""
    text = re.sub(r"0x[0-9a-fA-F]+|\b\d+(\.\d+)?\b", "N", text)
    text = re.sub(r"\(.*?\.lua[^)]*\)", "(file)", text)
    return text.strip()[:SIGNATURE_CAP]


def plain(line):
    """A log line without the original's class and method names (a Java exception text names them): its kind only."""
    if "NullPointerException" in line:
        return "an engine function got a nil argument (Java NullPointerException)"
    return re.sub(r"\s+at \w+\.\w+\(\w+\.java:\d+\)\.?", "", line)


def first_error(data, name):
    """The first error line the client log holds for the test; for a failure with no log error, a note (the shipped post-check says false)."""
    row = data["tests"].get(name) if data else None
    if not row:
        return ""
    if row.get("run_error"):
        return plain(row["run_error"].split(" [")[0].split(" | ")[0])
    lines = [x.strip() for x in row.get("log_errors", []) if x.strip()]
    for line in lines:
        if not line.endswith("Exception thrown"):
            return plain(line)
    if lines:
        return plain(lines[0])
    if row["result"] == "fail":
        return "(no error line: the test's own post-check failed)"
    if row["result"] == "hang":
        return f"(no error line: the window waited for the test for {row.get('ms', 0) // 1000} s, {row.get('hang_why') or 'limit'}; the action queue was empty)"
    return ""


def counts(stock, ours, st):
    names = list(catalog.TESTS)
    stock_pass = [n for n in names if st[n][0] in PASSING]
    ours_pass = [n for n in names if st[n][1] in PASSING]
    both = [n for n in names if st[n][0] in PASSING and st[n][1] in PASSING]
    fail_cause = {}
    for n in names:
        if st[n][0] in PASSING and st[n][1] not in PASSING:
            cause = catalog.TESTS[n][2][0]
            fail_cause.setdefault(cause, []).append(n)
    return {"total": len(names), "stock_pass": stock_pass, "ours_pass": ours_pass, "both": both, "ours_fail_by_cause": fail_cause}


def side_line(data, label):
    if data is None:
        return f"- {label}: no run yet."
    run = data.get("run", {})
    mode = run.get("mode", "?")
    note = f"; **blocked: {data['blocked']}**" if data.get("blocked") else ""
    return f"- {label}: run `{run.get('folder', '?')}` (mode {mode}, {'complete' if data.get('complete') else 'incomplete'}{note})."


def error_groups(stock, ours, st):
    groups = {}
    for n in catalog.TESTS:
        if st[n][0] in PASSING and st[n][1] not in PASSING:
            sig = signature(first_error(ours, n)) or f"(no error line; result {st[n][1]})"
            groups.setdefault(sig, []).append(n)
    return sorted(groups.items(), key=lambda kv: -len(kv[1]))


def shim_section(shim, st):
    """What fails behind the stand-ins for the names the engine lacks (a run with --shim); not the status of ours."""
    if shim is None:
        return []
    window = shim.get("window", {})
    names = list(catalog.TESTS)
    results = {n: result_of(shim, n) for n in names}
    counts = {}
    for n in names:
        counts[results[n]] = counts.get(results[n], 0) + 1
    lines = ["", "## Behind the stand-ins (ours with `--shim`; not the status of ours)", "",
             f"Run `{shim.get('run', {}).get('folder', '?')}`: the harness defined {json.dumps((window.get('shims') or {}).get('applied'))} (names the shipped window needs; the engine's answer is missing or not a number). Results: "
             + ", ".join(f"{k} {v}" for k, v in sorted(counts.items())) + f". The window itself said Success for {sum(1 for r in shim['tests'].values() if r['result'] == 'pass' or r.get('window_said') == 'pass')} of them: "
             "our engine does not call the error hook the window listens to, so a test whose set-up raised an error reads Success; the harness takes the error text it caught over the label.", "",
             "| Test | Stock | Ours with stand-ins | First error |", "|---|---|---|---|"]
    for n in names:
        lines.append(f"| `{n}` | {st[n][0]} | {results[n]} | `{first_error(shim, n)[:130].replace('|', '/')}` |")
    groups = {}
    for n in names:
        if results[n] not in PASSING and st[n][0] in PASSING:
            groups.setdefault(signature(first_error(shim, n)) or "(none)", []).append(n)
    lines += ["", "Stock-passing tests that still fail behind the stand-ins, by first error:", "", "| Error (numbers removed) | Tests | Which |", "|---|---|---|"]
    for sig, ns in sorted(groups.items(), key=lambda kv: -len(kv[1])):
        lines.append(f"| `{sig.replace('|', '/')}` | {len(ns)} | {', '.join(ns[:10])}{' ...' if len(ns) > 10 else ''} |")
    errors = shim.get("engine_errors") or []
    if errors:
        lines += ["", "Errors our client reported in this run (one line per distinct text, in order of first report):", ""]
        lines += [f"- `{e['text'].replace('`', ' ')}`" for e in errors[:60]]
    return lines


def repeat_section(stock):
    """Run-to-run: the other stock runs in the golden folder against the one shown."""
    if stock is None:
        return []
    shown = stock.get("run", {}).get("folder")
    lines = []
    for path in sorted((ROOT / ".local" / "golden" / "unit_tests").glob("*/results.json")):
        other = rs.load(path)
        if path.parent.name == shown or other.get("blocked") or len(other["tests"]) < len(catalog.TESTS):
            continue
        diff = [n for n in catalog.TESTS if other["tests"].get(n, {}).get("result") != stock["tests"].get(n, {}).get("result")]
        slow = [(n, other["tests"][n]["ms"], stock["tests"][n]["ms"]) for n in catalog.TESTS if other["tests"].get(n, {}).get("ms") and stock["tests"].get(n, {}).get("ms")]
        ratio = sorted(((abs(a - b) / max(a, b), n, a, b) for n, a, b in slow), reverse=True)[:3]
        lines.append(f"- Second stock run `{path.parent.name}` (mode {other.get('run', {}).get('mode')}): results differ in {len(diff)} of {len(catalog.TESTS)} tests"
                     + (f" ({', '.join(diff)})" if diff else "") + "; largest time differences: " + ", ".join(f"{n} {a} ms against {b} ms" for _, n, a, b in ratio) + ".")
    return (["", "## Run to run (stock)", ""] + lines) if lines else []


def render(stock, ours, st, shim=None):
    c = counts(stock, ours, st)
    window = (ours or {}).get("window", {}) if ours else {}
    lines = [f"# Unit tests: stock against ours", "",
             f"Regenerated by `python3 tools/parity/unit_tests/compare.py` ({date.today().isoformat()}); do not edit by hand. Inventory and how the tests work: [stock-unit-tests](stock-unit-tests.md).", "",
             side_line(stock, "Stock"), side_line(ours, "Ours"), "",
             "## Counts", "",
             f"- Tests in the window: **{c['total']}** in one category (Timed Actions); console tests: {len(catalog.CONSOLE_TESTS)}.",
             f"- **Pass in the stock: {len(c['stock_pass'])} of {c['total']}.**",
             f"- **Pass in ours: {len(c['ours_pass'])} of {c['total']}.**",
             f"- Pass in both (the gate's set, `check.py`): {len(c['both'])}; pass in the stock and fail in ours: {sum(len(v) for v in c['ours_fail_by_cause'].values())}.", ""]
    if stock and stock.get("window", {}).get("all_summary"):
        hang = (stock["window"].get("all_hang") or {}).get("name")
        lines += [f"- Stock, Run All Tests pass: {json.dumps(stock['window']['all_summary'])}" + (f"; the harness stopped it at `{hang}` (still running after the hang limit)." if hang else "."),
                  "  The per-test numbers above are those of the single pass (every Run button in turn).", ""]
    stock_counts, ours_counts = {}, {}
    for n in catalog.TESTS:
        stock_counts[st[n][0]] = stock_counts.get(st[n][0], 0) + 1
        ours_counts[st[n][1]] = ours_counts.get(st[n][1], 0) + 1
    lines += ["| Result | Stock | Ours |", "|---|---|---|"]
    for word in ("pass", "fail", "hang", "blocked", "untested"):
        lines.append(f"| {word} | {stock_counts.get(word, 0)} | {ours_counts.get(word, 0)} |")
    lines += ["", "## Ours fails where the stock passes, by cause (first engine area of the test)", ""]
    if ours is None:
        lines.append("No run of ours yet.")
    elif c["ours_fail_by_cause"]:
        lines += ["| Cause | Tests | Milestone | Task |", "|---|---|---|---|"]
        for cause, names in sorted(c["ours_fail_by_cause"].items(), key=lambda kv: -len(kv[1])):
            what, milestone, task = catalog.AREAS[cause]
            lines.append(f"| {cause}: {what} | {len(names)} | {milestone} | {task} |")
    else:
        lines.append("None (or no run of ours).")
    lines += ["", "## Ours fails by first error text (stock passes the same tests)", ""]
    groups = error_groups(stock, ours, st)
    if ours is None:
        lines.append("No run of ours yet.")
    elif groups:
        lines += ["| Error (numbers removed) | Tests | Which |", "|---|---|---|"]
        for sig, names in groups[:25]:
            lines.append(f"| `{sig.replace('|', '/')}` | {len(names)} | {', '.join(names[:8])}{' ...' if len(names) > 8 else ''} |")
    else:
        lines.append("None.")
    if window:
        lines += ["", "## The window on ours", "", f"- Debug Menu: `{json.dumps(window.get('debug_menu'))}`", f"- Dev buttons: `{json.dumps(window.get('debug_menu_dev_buttons'))}`",
                  f"- Categories: `{json.dumps(window.get('categories'))}`"]
    if ours and ours.get("engine_errors"):
        lines += ["", "## Errors our client reported (run of ours without stand-ins)", ""] + [f"- `{e['text'].replace('`', ' ')}`" for e in ours["engine_errors"][:30]]
    stock_fail = [n for n in catalog.TESTS if st[n][0] not in PASSING]
    lines += ["", "## Tests the stock itself does not pass", ""]
    if stock_fail:
        lines += ["| Test | Stock | First error line of the stock |", "|---|---|---|"]
        for n in stock_fail:
            lines.append(f"| `{n}` | {st[n][0]} | `{first_error(stock, n)[:160].replace('|', '/')}` |")
    else:
        lines.append("None (or no stock run).")
    if stock_fail:
        groups = {}
        for n in stock_fail:
            groups.setdefault(signature(first_error(stock, n)), []).append(n)
        lines += ["", "Grouped by the first error line of the stock:", "", "| Error (numbers removed) | Tests | Which |", "|---|---|---|"]
        for sig, names in sorted(groups.items(), key=lambda kv: -len(kv[1])):
            lines.append(f"| `{sig.replace('|', '/')}` | {len(names)} | {', '.join(names)} |")
    lines += ["", "## Every test", "", "| Test | Stock | Ours | First error of ours |", "|---|---|---|---|"]
    for n in catalog.TESTS:
        lines.append(f"| `{n}` | {st[n][0]} | {st[n][1]} | `{first_error(ours, n)[:110].replace('|', '/')}` |")
    lines += ["", "## Console tests", "", "| Test | Stock | Ours | First error of ours |", "|---|---|---|---|"]
    for n in catalog.CONSOLE_TESTS:
        err = ((ours or {}).get("console", {}).get(n) or {}).get("error") or ""
        lines.append(f"| `{n}` | {st[n][0]} | {st[n][1]} | `{plain(err)[:120].replace('|', '/')}` |")
    lines += repeat_section(stock)
    lines += shim_section(shim, st)
    return "\n".join(lines) + "\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock", default=None)
    ap.add_argument("--ours", default=None)
    args = ap.parse_args()
    stock, ours = load_side("stock", args.stock), load_side("ours", args.ours)
    st = statuses(stock, ours)
    STATUS_DOC.write_text(render(stock, ours, st, load_side("shim")))
    inventory.write_all(st)
    c = counts(stock, ours, st)
    print(f"tests {c['total']}  stock pass {len(c['stock_pass'])}  ours pass {len(c['ours_pass'])}  both {len(c['both'])}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
