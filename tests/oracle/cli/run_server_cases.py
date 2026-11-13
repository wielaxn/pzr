#!/usr/bin/env python3
"""Runs the stock dedicated server cases of spec/ui/command-line.md one after the other (tests/oracle/cli/server_run.py each).

    python3 tests/oracle/cli/run_server_cases.py [NAME ...]      # no names: every case; results in .local/cli/<case>/
    python3 tests/oracle/cli/run_server_cases.py --list

The argument errors end the process by themselves in a few seconds; the effect cases run to the "server is listening" line (about 20 s).
One stock server at a time, silent (a server has no sound device), scratch folders. Check the results with tests/oracle/cli/check_cli.py.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import server_run  # noqa: E402

LISTENING = r"server is listening on port"
BANNER = r"server name is|expected|empty argument|invalid username|Shutdown handling"
EFFECT = ["-nosteam", "-servername", "clitest", "-adminusername", "cliadmin", "-adminpassword", "pw"]

# name: (marker, extra server_run options, arguments)
CASES = {
    "effects": (LISTENING, [], EFFECT + ["-seed=1", "-seed=12345", "-port", "17011", "-port", "17013", "-udpport", "17012", "-steamvac", "false", "-ip", "127.0.0.1"]),
    "coop": (r"coop mode enabled|server name is", [], ["-nosteam", "-coop", "-servername", "clitest", "-adminpassword", "pw"]),
    "unknown": (r"server name is", [],
                ["-nosteam", "-bogus", "--help", "-h", "-?", "stray", "-NoSteam", "-servername=zzz", "-port=1", "-cachedir", "@SCRATCH@/x",
                 "-debug", "-console_dot_txt_size_kb=600", "-anti-cheats", "-debuglog", "-SEED=1", "-seed", "-gui=1", "-servername", "-debug"]),
    "name-eats-option": (r"server name is", [], ["-servername", "-nosteam"]),
    "err-name-missing": (BANNER, [], ["-nosteam", "-servername"]),
    "err-name-empty": (BANNER, [], ["-nosteam", "-servername", ""]),
    "err-name-blank": (BANNER, [], ["-nosteam", "-servername", "   "]),
    "err-adminuser-missing": (BANNER, [], ["-nosteam", "-adminusername"]),
    "err-adminuser-dot": (BANNER, [], ["-nosteam", "-adminusername", "a.b"]),
    "err-adminuser-short": (BANNER, [], ["-nosteam", "-adminusername", "x"]),
    "err-adminuser-admin-prefix": (BANNER, [], ["-nosteam", "-adminusername", "administrator"]),
    "err-adminuser-long": (BANNER, [], ["-nosteam", "-adminusername", "a" * 33]),
    "err-adminpass-missing": (BANNER, [], ["-nosteam", "-adminpassword"]),
    "err-adminpass-empty": (BANNER, [], ["-nosteam", "-adminpassword", ""]),
    "err-port-missing": (BANNER, [], ["-nosteam", "-port"]),
    "err-port-text": (BANNER, [], ["-nosteam", "-port", "abc"]),
    "err-port-empty": (BANNER, [], ["-nosteam", "-port", ""]),
    "err-udpport-text": (BANNER, [], ["-nosteam", "-udpport", "1.5"]),
    "err-ip-missing": (BANNER, [], ["-nosteam", "-ip"]),
    "err-ip-short": (BANNER, [], ["-nosteam", "-ip", "1.2.3"]),
    "err-ip-range": (BANNER, [], ["-nosteam", "-ip", "300.1.1.1"]),
    "err-ip-empty": (BANNER, [], ["-nosteam", "-ip", ""]),
    "err-steamvac-text": (BANNER, [], ["-nosteam", "-steamvac", "maybe"]),
    "err-steamvac-missing": (BANNER, [], ["-nosteam", "-steamvac"]),
    "port-zero": (LISTENING, [], EFFECT + ["-port", "0", "-udpport", "17022"]),
    "port-negative": (LISTENING, [], EFFECT + ["-port", "-5", "-udpport", "17022"]),
    "port-high": (LISTENING, [], EFFECT + ["-port", "70000", "-udpport", "17022"]),
    "port-spaces": (LISTENING, [], EFFECT + ["-port", " 17031 ", "-udpport", "17032"]),
    "steamvac-case": (r"server name is", [], EFFECT + ["-steamvac", "TRUE"]),
    "default-home": (r"server name is", ["--no-cachedir"], ["-nosteam", "-servername", "clitest"]),
    "cachedir-property": (r"server name is", ["--no-cachedir", "--jopt=-Ddeployment.user.cachedir=@SCRATCH@/dep"], ["-nosteam", "-servername", "clitest"]),
    "seed-twice-a": (r"Initialising Server Systems", [], EFFECT + ["-seed=7", "-seed=8"]),
    "seed-twice-b": (r"Initialising Server Systems", [], EFFECT + ["-seed=8", "-seed=7"]),
    "seed-late": (LISTENING, [], EFFECT + ["-seed=7", "-seed=8"]),
    "seed-empty": (r"Initialising Server Systems", [], EFFECT + ["-seed="]),
    "no-worldgen": (r"Initialising Server Systems", [], EFFECT + ["-no-worldgen", "-no-foraging", "-no-attachment"]),
}


def main(argv):
    if argv == ["--list"]:
        print("\n".join(CASES))
        return 0
    names = argv or list(CASES)
    for name in names:
        marker, extra, args = CASES[name]
        server_run.main([f"srv-{name}", "--marker", marker, "--grace", "1.5", *extra, "--", *args])
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
