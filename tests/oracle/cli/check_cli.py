#!/usr/bin/env python3
"""Checks the measured rules of spec/ui/command-line.md against the stock server runs of tests/oracle/cli/run_server_cases.py,
and the tables spec/ui/command-line-*.tsv for shape (nothing here is used by the engine).

    python3 tests/oracle/cli/check_cli.py            # the runs under .local/cli/ (run run_server_cases.py first) and the tables
    python3 tests/oracle/cli/check_cli.py --tables   # only the tables

Exit status 0 when every check passes. Standard library only.
"""
import re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
WORK = ROOT / ".local" / "cli"
SPEC = ROOT / "spec" / "ui"
FATES = {"stock", "stock-noop", "holder", "holder-temporary", "delete", "both layers", "none"}
CONFIRMATIONS = ("M", "S", "L", "D")

results = []


def check(name, ok, detail=""):
    results.append((name, bool(ok)))
    print(("PASS " if ok else "FAIL ") + name + (f"  [{detail}]" if detail else ""))


def text(case, name="stdout.txt"):
    p = WORK / f"srv-{case}" / name
    return p.read_text(errors="replace") if p.exists() else None


def banner_lines(case):
    """The General lines after the revision line (where argument messages are written), without the prefix."""
    out = text(case)
    if out is None:
        return None
    lines = out.splitlines()
    start = next((i for i, l in enumerate(lines) if "> revision=" in l), None)
    if start is None:
        return None
    return [re.sub(r"^LOG  : General +f:\d+ st:[\d,]+> ", "", l) for l in lines[start + 1:]]


def tsv(path):
    lines = Path(path).read_text().splitlines()
    head = lines[0].split("\t")
    rows = []
    for n, l in enumerate(lines[1:], 2):
        cells = l.split("\t")
        if len(cells) != len(head):
            check(f"{Path(path).name} line {n} has {len(head)} cells", False, f"{len(cells)}")
        rows.append(dict(zip(head, cells)))
    return rows


def check_tables():
    args = tsv(SPEC / "command-line-args.tsv")
    ids = [r["id"] for r in args]
    check("args table: ids unique", len(ids) == len(set(ids)))
    check("args table: every row has a confirmation letter", all(r["confirmation"].startswith(CONFIRMATIONS) for r in args))
    check("args table: every fate is known", all(r["fate"].split(";")[0].split(" ")[0].rstrip(",") in FATES or r["fate"].startswith(("stock", "none")) for r in args))
    spellings = {(r["program"], r["spelling"]) for r in args}
    check("args table: no spelling twice per program", len(spellings) == len(args))
    for fam in ("client", "server", "client+server", "launcher"):
        check(f"args table: has {fam} rows", any(r["program"] == fam for r in args))
    props = tsv(SPEC / "command-line-properties.tsv")
    check("properties table: ids unique", len({r['id'] for r in props}) == len(props))
    ours = tsv(SPEC / "command-line-ours.tsv")
    check("ours table: every row has a known fate", all(r["fate"] in FATES for r in ours))
    check("ours table: every deleted flag names its stock spelling", all(r["stock_equivalent"] for r in ours if r["fate"] == "delete"))


ERRORS = {
    "err-name-missing": r'expected argument after "-servername"',
    "err-name-empty": r'empty argument given to "-servername"',
    "err-name-blank": r'empty argument given to "-servername"',
    "err-adminuser-missing": r'expected argument after "-adminusername"',
    "err-adminuser-dot": r'invalid username given to "-adminusername"',
    "err-adminuser-short": r'invalid username given to "-adminusername"',
    "err-adminuser-admin-prefix": r'invalid username given to "-adminusername"',
    "err-adminuser-long": r'invalid username given to "-adminusername"',
    "err-adminpass-missing": r'expected argument after "-adminpassword"',
    "err-adminpass-empty": r'empty argument given to "-adminpassword"',
    "err-port-missing": r'expected argument after "-port"',
    "err-port-text": r'expected an integer after "-port"',
    "err-port-empty": r'empty argument given to "-port"',
    "err-udpport-text": r'expected an integer after "-udpport"',
    "err-ip-missing": r'expected argument after "-ip"',
    "err-ip-short": r'expected IP address after "-ip", got "1.2.3"',
    "err-ip-range": r'expected IP address after "-ip", got "300.1.1.1"',
    "err-ip-empty": r'empty argument given to ',
    "err-steamvac-text": r'expected true or false after "-steamvac"',
    "err-steamvac-missing": r'expected argument after "-steamvac"',
}
UNKNOWN_IN_ORDER = ["-bogus", "--help", "-h", "-?", "stray", "-NoSteam", "-servername=zzz", "-port=1", "-cachedir", "-debug",
                    "-console_dot_txt_size_kb=600", "-anti-cheats", "-debuglog", "-SEED=1", "-seed", "-gui=1"]


def check_runs():
    for case, pattern in ERRORS.items():
        lines = banner_lines(case)
        if lines is None:
            check(f"{case}: run present", False, "missing; run run_server_cases.py")
            continue
        check(f"{case}: first line after the banner is the message", bool(lines) and re.search(pattern, lines[0]) is not None, lines[0] if lines else "")
        check(f"{case}: no server name line (the process ends at once)", not any(l.startswith("server name is") for l in lines))
        check(f"{case}: the start script's exit status is 0", "script exit code 0" in (text(case, "exit.txt") or ""))
    lines = banner_lines("unknown")
    if lines is not None:
        got = [m.group(1) for l in lines if (m := re.match(r'unknown option "(.*)"$', l))]
        got = [g for g in got if "/.local/scratch/" not in g]
        check("unknown: one line per unknown word, in argument order", got == UNKNOWN_IN_ORDER, str(got))
        check("unknown: the process goes on to the server name line", any(l.startswith("server name is") for l in lines))
        check("unknown: -nosteam is not unknown", '-nosteam' not in got)
        check("unknown: the value of an unknown -cachedir stays a word of its own", any("/x" in l and l.startswith("unknown option") for l in lines))
        check("unknown: a trailing -servername takes the next word even when it looks like an option",
              any(l == 'server name is "-debug"' for l in lines))
    lines = banner_lines("name-eats-option")
    check("name-eats-option: -servername -nosteam names the server -nosteam", lines is not None and 'server name is "-nosteam"' in lines)
    eff = text("effects")
    if eff is not None:
        check("effects: the account named by -adminusername is created", "Administrator account 'cliadmin' created." in eff)
        check("effects: the -adminpassword line", "admin password changed via -adminpassword option" in eff)
        check("effects: the last -port wins and is the one logged", "server is listening on port 17013" in eff)
        ini = text("effects", "clitest.ini") or ""
        check("effects: ini DefaultPort=17013", "\nDefaultPort=17013\n" in ini)
        check("effects: ini UDPPort=17012", "\nUDPPort=17012\n" in ini)
        check("effects: ini SteamVAC=false", "\nSteamVAC=false\n" in ini)
        check("effects: with two -seed= the first one wins", "\nSeed=1\n" in ini)
        sock = text("effects", "sockets.txt") or ""
        check("effects: the socket is bound to the -ip address and the -port", "127.0.0.1:17013" in sock, sock.strip())
    for case, want in (("port-zero", "0"), ("port-negative", "16261"), ("port-high", "16261"), ("port-spaces", "17031")):
        out = text(case)
        if out is not None:
            check(f"{case}: logged port {want}", f"server is listening on port {want}\n" in out + "\n")
    zero = text("port-zero", "sockets.txt")
    if zero is not None:
        m = re.search(r"0\.0\.0\.0:(\d+)", zero)
        check("port-zero: a free port was bound on all addresses", bool(m) and int(m.group(1)) > 1024, zero.strip())
    for case, want in (("seed-twice-a", "7"), ("seed-twice-b", "8")):
        ini = text(case, "clitest.ini")
        if ini is not None:
            check(f"{case}: the ini written at start-up holds the first -seed= ({want})", f"\nSeed={want}\n" in ini)
    ini = text("seed-late", "clitest.ini")
    if ini is not None:
        check("seed-late: once the world runs, ini and world seed are the first -seed= (7)", "\nSeed=7\n" in ini and "World seed: 7 " in (text("seed-late") or ""))
    ini = text("seed-empty", "clitest.ini")
    if ini is not None:
        check("seed-empty: -seed= gives an empty Seed", "\nSeed=\n" in ini)
    ini = text("no-worldgen", "clitest.ini")
    if ini is not None:
        check("no-worldgen: without -seed= the Seed is 16 random letters", re.search(r"\nSeed=[A-Za-z]{16}\n", ini) is not None)
    for case, folder in (("default-home", "home/Zomboid/server-console.txt"), ("cachedir-property", "dep/Zomboid/server-console.txt")):
        files = text(case, "files.tsv")
        if files is not None:
            check(f"{case}: the cache folder is {folder.rsplit('/', 1)[0]}", folder in files)
    files = text("coop", "files.tsv")
    if files is not None:
        check("coop: coop-console.txt is written and server-console.txt is not", "coop-console.txt" in files and "server-console.txt" not in files)
        out = text("coop") or ""
        check("coop: the pipe to the host starts with info@coop mode enabled", out.startswith("info@coop mode enabled"))
    steamvac = text("steamvac-case")
    if steamvac is not None:
        check("steamvac-case: -steamvac TRUE is accepted", 'server name is "clitest"' in steamvac)


def main(argv):
    check_tables()
    if argv != ["--tables"]:
        check_runs()
    bad = [n for n, ok in results if not ok]
    print(f"{len(results) - len(bad)} of {len(results)} checks pass")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
