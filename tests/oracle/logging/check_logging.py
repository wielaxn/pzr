#!/usr/bin/env python3
"""Checks the logging rules of spec/ui/logging.md against stock runs (nothing here is used by the engine).

    python3 tests/oracle/logging/check_logging.py                 # the three stock runs of tests/oracle/logging/run.py under .local/logging/
    python3 tests/oracle/logging/check_logging.py --console FILE [--debuglog FILE]   # line-shape coverage of any console / DebugLog file
    python3 tests/oracle/logging/check_logging.py --selftest      # the regexes against literal example lines

Runs it expects (made by `tests/oracle/logging/run.py`):
  flags      -debuglog=Zombie,-Network,General,Bogus,+Sound -disablelog=Mod,Nothing -useTimeStampedLogFileNames=false
             -debugLogFile=lgprobe -console_dot_txt_size_kb=512, with --flood 7000
  debugprop  the Java property debug=true
  disableall -disablelog=All
Exit status 0 when every check passes. Standard library only.
"""
import argparse, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
WORK = ROOT / ".local/logging"

LEVELS = ("TRACE: ", "NOISE: ", "DEBUG: ", "LOG  : ", "WARN : ", "ERROR: ")
# LEVEL, category padded to 12 (longer names are not cut), frame, optional wall ms, optional server ms, optional caller, text
CONSOLE_LINE = re.compile(
    r"^(?P<level>TRACE: |NOISE: |DEBUG: |LOG  : |WARN : |ERROR: )(?P<cat>[A-Za-z]{1,40}) *"
    r" f:(?P<frame>\d+)(?: t:(?P<wall>\d+))?(?: st:(?P<st>\d{1,3}(?:,\d{3})*))?"
    r"(?: at (?P<caller>.*?))?> ?(?P<text>.*)$")
FILE_PREFIX = re.compile(r"^\[(\d\d)-(\d\d)-(\d\d) (\d\d):(\d\d):(\d\d)\.(\d{3})\] ")
TABLE_LINE = re.compile(r"^ *(?P<cat>[A-Za-z]+): (?P<lvl>Trace|Noise|Debug|General|Warning|Error)$")
STAMP_NAME = re.compile(r"^\d{4}-\d\d-\d\d_\d\d-\d\d_(?P<kind>.+)\.txt$")

results = []


def check(name, ok, detail=""):
    results.append((name, bool(ok)))
    print(("PASS " if ok else "FAIL ") + name + (f"  [{detail}]" if detail else ""))


def lines_of(path):
    return Path(path).read_text(errors="replace").split("\n")


def console_kinds(lines):
    """Counts of line shapes in a console file: stock lines, continuation lines (no level word)."""
    shaped = cont = 0
    for ln in lines:
        if not ln:
            continue
        if CONSOLE_LINE.match(ln):
            shaped += 1
        else:
            cont += 1
    return shaped, cont


def file_line_to_console(ln):
    """A DebugLog file line without its time stamp and trailing full stop, or None when it has no time stamp."""
    m = FILE_PREFIX.match(ln)
    if not m:
        return None
    body = ln[m.end():]
    return body[:-1] if body.endswith(".") else body


def probe_sev(path):
    sev = {}
    for ln in lines_of(path):
        if ln.startswith("P sev "):
            name, rest = ln[6:].split("=", 1)
            sev[name] = rest.split(" ")[0]
    return sev


def parse_table(lines):
    """The 'Logs configuration:' table of a console or DebugLog file: {category: level}, plus the Default line."""
    out, on = {}, False
    for ln in lines:
        body = file_line_to_console(ln) or ln
        m = CONSOLE_LINE.match(body)
        text = m.group("text") if m else ""
        if text.startswith("Logs configuration:"):
            on = True
            continue
        if on:
            t = TABLE_LINE.match(text)
            if t:
                out[t.group("cat")] = t.group("lvl")
            else:
                break
    return out


def run_flags():
    d = WORK / "flags"
    if not d.exists():
        print("skip flags: run tests/oracle/logging/run.py flags ... first")
        return
    sev = probe_sev(d / "probe_out.txt")
    check("flags: 76 categories read back by Lua", len(sev) == 76, str(len(sev)))
    check("flags: -debuglog Zombie and +Sound turn General on", sev.get("Zombie") == "General" and sev.get("Sound") == "General")
    check("flags: -debuglog -Network turns it Off", sev.get("Network") == "Off")
    check("flags: -disablelog Mod turns it Off", sev.get("Mod") == "Off")
    check("flags: unknown names are ignored, nothing else changed",
          sorted(k for k, v in sev.items() if v == "Off") == ["DetailedInfo", "Mod", "Network"]
          and sorted(k for k, v in sev.items() if v == "General") == ["ClientCommand", "General", "Lua", "Multiplayer", "Sound", "Zombie"])
    logs = sorted(p.name for p in (d / "Logs").iterdir())
    check("flags: no time stamp and the prefix on every Logs file",
          logs == ["lgprobe_DebugLog-server.txt", "lgprobe_LGPROBE_custom.txt", "lgprobe_admin.txt", "lgprobe_chat.txt"], str(logs))
    dl = lines_of(d / "Logs/lgprobe_DebugLog-server.txt")
    table = parse_table(dl)
    check("flags: the printed table lists the non-Off categories only, with their levels",
          table.get("Zombie") == "General" and "Network" not in table and "Mod" not in table and table.get("Packet") == "Warning"
          and table.get("Default") == "Warning" and "DetailedInfo" not in table, str(len(table)))
    con = lines_of(d / "server-console.txt")
    sz = (d / "server-console.txt").stat().st_size
    check("flags: console.txt restarted below the 512 KB limit (size)", sz <= 512 * 1024, str(sz))
    first = next((l for l in con if l), "")
    check("flags: after the restart the console starts in the middle of the flood, banner gone", "LGPROBE flood" in first and "version=" not in "".join(con[:200]))
    check("flags: the DebugLog file kept everything (no 512 KB limit on it)", len(dl) > 8000, str(len(dl)))
    text = "\n".join(dl)
    check("flags: Lua print is category Lua, level LOG, arguments joined by a tab",
          "LOG  : Lua          f:0 st:" in text and "LGPROBE print\ttwo\t3\tnil\ttrue." in text)
    check("flags: a multi-line print gives a raw continuation line", "LGPROBE print multi\nline second line." in text)
    check("flags: print(nil) writes nil, print of an empty string writes an empty text",
          re.search(r"> nil\.\n", text) is not None and re.search(r"Lua {10}f:0 st:[\d,]+> \.\n", text) is not None)
    check("flags: a category at General shows println, warn and error", all(s in text for s in (
        "LOG  : Zombie       f:0 st:", "WARN : Zombie       f:0 st:", "ERROR: Zombie       f:0 st:")))
    check("flags: debugln, trace, noise and debugOnceln are below General and write nothing",
          not any(w in text for w in ("Lua debugln", "Lua trace", "Lua noise", "Zombie debugln", "Zombie once")))
    check("flags: warnOnce writes its text once", text.count("Zombie warnOnce") == 1)
    check("flags: writes to a category that is Off (Network, Mod) are dropped", "Network println" not in text and "Mod println" not in text)
    check("flags: warn and error lines carry ' at <caller>' padded to 36 and a '>'",
          re.search(r"WARN : Lua {10}f:0 st:[\d,]+ at Lua\(Vanilla\)\.stdin {18}> LGPROBE Lua warn\.", text) is not None)
    custom = lines_of(d / "Logs/lgprobe_LGPROBE_custom.txt")
    check("flags: writeLog lines are '[stamp] text.' and a trailing line break is cut before the full stop",
          [FILE_PREFIX.sub("", l) for l in custom if l] == ["LGPROBE writeLog text.", "LGPROBE writeLog second."])
    check("flags: an uncaught Lua error writes the error block",
          "dumping Lua stack trace" in text and "STACK TRACE" in text and "> Exception thrown" in text and "attempted index" in text)
    check("flags: a pcall-caught error also writes an 'Exception thrown' block with its stack",
          "Lua(Vanilla).pcall> Exception thrown" in text)
    consoleless = [l for l in con if l and not CONSOLE_LINE.match(l) and not l.startswith(("\t", "-"))]
    check("flags: console lines have no time stamp and no trailing full stop (shape check on the kept tail)",
          not any(FILE_PREFIX.match(l) for l in con) and all(not l.endswith(".") for l in con[:50] if l.startswith("LOG")), f"{len(consoleless)} raw lines")


def run_debugprop():
    d = WORK / "debugprop"
    if not d.exists():
        print("skip debugprop")
        return
    sev = probe_sev(d / "probe_out.txt")
    check("debug: every category is General, DetailedInfo included", len(sev) == 76 and set(sev.values()) == {"General"})
    first = (d / "probe_out.txt").read_text().split("\n")[0]
    check("debug: getDebug, isDebugEnabled and the core flag are true", first.endswith("getDebug=true isDebugEnabled=true core=true"))
    dl = "\n".join(lines_of(next((d / "Logs").glob("*DebugLog-server.txt"))))
    check("debug: DetailedInfo lines appear (paths, backup directories)", "DetailedInfo f:0 st:" in dl)
    check("debug: a Lua error adds a second block headed 'DEBUG-MODE STACK TRACE:'", "ERROR: Lua          f:0 st:" in dl and "DEBUG-MODE STACK TRACE:." in dl)
    names = sorted(p.name for p in (d / "Logs").iterdir())
    check("debug: Logs files carry the start stamp YYYY-MM-DD_HH-MM",
          all(STAMP_NAME.match(n) for n in names) and len({n[:16] for n in names}) == 1, str(names))


def run_disableall():
    d = WORK / "disableall"
    if not d.exists():
        print("skip disableall")
        return
    sev = probe_sev(d / "probe_out.txt")
    check("disableall: every category is Off (General included)", len(sev) == 76 and set(sev.values()) == {"Off"})
    con = [l for l in lines_of(d / "server-console.txt") if l]
    pre = [l for l in con if "LGPROBE" in l]
    check("disableall: nothing after the arguments are applied reaches the console (print included)", not pre and len(con) <= 12, str(len(con)))
    names = sorted(p.name for p in (d / "Logs").iterdir())
    kinds = sorted(STAMP_NAME.match(n).group("kind") for n in names)
    check("disableall: the files that do not go through a category are unaffected (chat, admin, writeLog)",
          kinds == ["DebugLog-server", "LGPROBE_custom", "admin", "chat"], str(kinds))
    check("disableall: the writeLog file still has its lines", sum(1 for l in lines_of(d / f"Logs/{[n for n in names if 'LGPROBE' in n][0]}") if l) == 2)


def shape_report(console, debuglog):
    if console:
        shaped, cont = console_kinds(lines_of(console))
        check(f"shape: {Path(console).name}: lines are stock lines or raw continuation lines", shaped > 0, f"{shaped} stock, {cont} continuation")
        bad = [l for l in lines_of(console) if l.startswith(("LOG", "WARN", "ERROR", "DEBUG", "TRACE", "NOISE")) and not CONSOLE_LINE.match(l)]
        check("shape: every line that starts with a level word matches the line shape", not bad, str(bad[:2]))
    if debuglog:
        n = bad = 0
        for ln in lines_of(debuglog):
            if FILE_PREFIX.match(ln):
                n += 1
                body = file_line_to_console(ln)
                if not CONSOLE_LINE.match(body) and not re.match(r"^\[(info|INFO|LOG)\]", body):
                    bad += 1
        check(f"shape: {Path(debuglog).name}: every stamped line is a console line plus stamp and full stop", bad == 0, f"{n} stamped, {bad} odd")
        if console:
            c = [file_line_to_console(l) for l in lines_of(debuglog) if FILE_PREFIX.match(l)]
            k = [l for l in lines_of(console) if CONSOLE_LINE.match(l)]
            check("shape: the DebugLog file holds the console's stock lines, in order", c == k, f"{len(c)} against {len(k)}")


def selftest():
    ok = [
        "LOG  : General      f:0> version=42.22.0 e013dbb529 demo=false",
        "LOG  : Lua          f:0 st:449,366,086> LGPROBE print one string",
        "WARN : Lua          f:0 at Lua(Vanilla).namedColorToTable      > env.lua-> namedColorToTable color not found: X",
        "ERROR: General      f:1 st:449,366,857> Lua(Vanilla).boom> Exception thrown",
        "LOG  : NetworkFileDebug f:12 t:1794456059627> x",
    ]
    for ln in ok:
        check("selftest: matches " + ln[:50], CONSOLE_LINE.match(ln) is not None)
    stamped = "[11-11-26 23:04:38.590] LOG  : General      f:0 st:449,350,902> You can setup the log levels in the debuglog-server.cfg file."
    check("selftest: file line = stamp + console line + full stop", file_line_to_console(stamped) == stamped[24:-1] and CONSOLE_LINE.match(file_line_to_console(stamped)))
    check("selftest: a continuation line is not a stock line", CONSOLE_LINE.match("\tLua(Vanilla).boom(roomtones.lua:67)") is None)


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--selftest", action="store_true")
    ap.add_argument("--console")
    ap.add_argument("--debuglog")
    args = ap.parse_args(argv)
    if args.selftest:
        selftest()
    elif args.console or args.debuglog:
        shape_report(args.console, args.debuglog)
    else:
        selftest()
        run_flags()
        run_debugprop()
        run_disableall()
    bad = [n for n, ok in results if not ok]
    print(f"{len(results) - len(bad)} of {len(results)} checks pass")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
