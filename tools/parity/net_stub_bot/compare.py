#!/usr/bin/env python3
"""Judge harness net_stub_bot: the Python bot and the Rust client session against the replay stub server.

    python3 tools/parity/net_stub_bot/compare.py [--engine-dir DIR]
    python3 tools/parity/net_stub_bot/compare.py --self-test

Reads rust.json and python.json (format `pzr-net-session/1`) and server.json (`pzr-net-stub-server/1`). Checks:
  * both clients reached the world, none was denied, kicked or closed, and each stayed in the world for its time;
  * 0 decode errors and 0 bad datagrams or messages on the clients;
  * the server logged 0 decode errors and 0 unexpected packets, accepted both logins and put both players in the world;
  * the data sets have the sizes of the recorded stock session (133,350 bytes for set 0, ...), the connection details
    the 137 options and four spawn regions;
  * each client received the chunks it asked for apart from a small ratio in flight, and the clock sync (106) came
    every 10 s.
Packets the server could not answer are listed (they are the next work items), not failed.
Exit status 0 pass, 1 differences, 3 the harness could not run here (BLOCKED).
"""
import argparse
import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from net_engine import engine_dir, write_verdict  # noqa: E402
HERE = Path(__file__).resolve().parent
ENGINE_DIR = engine_dir("net_stub_bot")
EXIT_PASS, EXIT_DIFFERENT, EXIT_BLOCKED = 0, 1, 3
EXPECTED_OPTIONS = 137
EXPECTED_REGIONS = 4
CLOCK_SYNC = "106"


def settings():
    return tomllib.loads((HERE / "scenario.toml").read_text())["compare"]


def check_client(report, cfg):
    name = report.get("client", "?")
    problems = []
    if not report.get("reached_world") or report.get("phase") != "in_world":
        problems.append(f"{name}: did not reach the world (phase {report.get('phase')}, closed {report.get('closed')})")
        return problems
    if report.get("denied"):
        problems.append(f"{name}: login refused: {report['denied']}")
    if report.get("closed"):
        problems.append(f"{name}: the connection ended: {report['closed']}")
    packets, transport = report.get("packets", {}), report.get("transport", {})
    if packets.get("failed"):
        problems.append(f"{name}: {packets['failed']} decode errors")
    if transport.get("bad_datagrams") or transport.get("bad_messages"):
        problems.append(f"{name}: {transport.get('bad_datagrams')} bad datagrams, {transport.get('bad_messages')} bad messages")
    problems += check_content(report, cfg, name)
    problems += check_chunks(report, cfg, name)
    return problems


def check_content(report, cfg, name):
    problems = []
    sizes = {str(k): v for k, v in cfg["data_set_sizes"].items()}
    got = report.get("data_sets", {})
    for number, size in sizes.items():
        if got.get(number) != size:
            problems.append(f"{name}: data set {number} is {got.get(number)} bytes, the recording has {size}")
    details = report.get("details") or {}
    if details.get("options") != EXPECTED_OPTIONS:
        problems.append(f"{name}: {details.get('options')} server options, expected {EXPECTED_OPTIONS}")
    if len(report.get("regions", [])) != EXPECTED_REGIONS:
        problems.append(f"{name}: {len(report.get('regions', []))} spawn regions, expected {EXPECTED_REGIONS}")
    return problems


def check_chunks(report, cfg, name):
    chunks = report.get("chunks", {})
    wanted = cfg["chunks_requested"] * cfg["chunks_complete_ratio"]
    if chunks.get("loaded", 0) < wanted:
        return [f"{name}: {chunks.get('loaded')} chunks loaded of {chunks.get('requested')} asked, need {wanted:.0f}"]
    return []


def check_server(server, cfg):
    problems = []
    if server.get("decode_errors"):
        problems.append(f"server: {server['decode_errors']} decode errors")
    if server.get("unexpected_total"):
        problems.append(f"server: {server['unexpected_total']} unexpected packets: {server.get('unexpected')}")
    if server.get("logins_accepted") != 2 or server.get("entered_world") != 2:
        problems.append(f"server: {server.get('logins_accepted')} logins accepted and {server.get('entered_world')} players "
                        f"in the world, expected 2 and 2")
    if server.get("logins_denied"):
        problems.append(f"server: {server['logins_denied']} logins refused")
    return problems


def check_clock(python, cfg):
    syncs = python.get("packets", {}).get("by_type", {}).get(CLOCK_SYNC, 0)
    if syncs < cfg["min_clock_syncs"]:
        return [f"python: {syncs} clock syncs (106) in the session, need {cfg['min_clock_syncs']}"]
    return []


def judge(rust, python, server, cfg):
    """Problems as readable lines (empty: pass) and a one-line summary."""
    problems = check_client(rust, cfg) + check_client(python, cfg) + check_server(server, cfg) + check_clock(python, cfg)
    unanswered = server.get("unanswered", {})
    summary = (f"rust {rust.get('packets', {}).get('total')} packets, python {python.get('packets', {}).get('total')}; "
               f"server decode errors {server.get('decode_errors')}, unexpected {server.get('unexpected_total')}, "
               f"unanswered types {sorted(unanswered, key=int)}")
    return problems, summary


def run(engine_dir: Path):
    if (engine_dir / "blocked.json").exists():
        print("BLOCKED: " + json.loads((engine_dir / "blocked.json").read_text())["reason"])
        return EXIT_BLOCKED
    try:
        rust, python, server = (json.loads((engine_dir / name).read_text()) for name in ("rust.json", "python.json", "server.json"))
    except (OSError, ValueError) as e:
        print(f"FAIL: a report is missing ({e}); the probe did not finish")
        return EXIT_DIFFERENT
    problems, summary = judge(rust, python, server, settings())
    write_verdict(engine_dir, "net_stub_bot", problems)
    if problems:
        print("FAIL: " + summary)
        for line in problems:
            print("  - " + line)
        return EXIT_DIFFERENT
    print("PASS: " + summary)
    return EXIT_PASS


def self_test():
    cfg = settings()
    client = {"client": "x", "reached_world": True, "phase": "in_world", "denied": None, "closed": None,
              "packets": {"failed": 0, "total": 10, "by_type": {CLOCK_SYNC: 3}}, "transport": {"bad_datagrams": 0, "bad_messages": 0},
              "data_sets": {str(k): v for k, v in cfg["data_set_sizes"].items()}, "details": {"options": 137},
              "regions": ["a", "b", "c", "d"], "chunks": {"loaded": 169, "requested": 169}}
    server = {"decode_errors": 0, "unexpected_total": 0, "logins_accepted": 2, "entered_world": 2, "logins_denied": 0, "unanswered": {}}
    assert judge(client, client, server, cfg)[0] == [], "a clean run passes"
    bad = dict(server, decode_errors=1)
    assert any("decode errors" in p for p in judge(client, client, bad, cfg)[0])
    bad = dict(server, unexpected_total=2, unexpected={"7": 2})
    assert any("unexpected" in p for p in judge(client, client, bad, cfg)[0])
    short = dict(client, chunks={"loaded": 100, "requested": 169})
    assert any("chunks loaded" in p for p in judge(short, client, server, cfg)[0])
    closed = dict(client, closed="timed out")
    assert any("connection ended" in p for p in judge(client, closed, server, cfg)[0])
    wrong = dict(client, data_sets={"0": 5})
    assert any("data set 0" in p for p in judge(wrong, client, server, cfg)[0])
    print("self-test ok")
    return EXIT_PASS


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--engine-dir", default=str(ENGINE_DIR))
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    return self_test() if args.self_test else run(Path(args.engine_dir))


if __name__ == "__main__":
    sys.exit(main())
