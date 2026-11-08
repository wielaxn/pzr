#!/usr/bin/env python3
"""Compare the Rust client session's report with the Python bot's against the same stock server (harness net_session).

    python3 tools/parity/net_session/compare.py [--engine-dir DIR] [--show N]
    python3 tools/parity/net_session/compare.py --self-test

Both reports have format `pzr-net-session/1` (the Rust probe and python_side.py write the same shape). Checks:
  * both sessions reached the world, none was denied, kicked or closed early;
  * 0 decode errors and 0 undecodable datagrams or messages on both sides;
  * the spawn regions and the connection details (map, player limit, mods, option count) are equal;
  * the packet types listed in scenario.toml `deterministic_s2c` arrived equally often; data sets 1 to 5 are equal in
    size, set 0 (connection details) within a tolerance;
  * the order in which those types first appeared is equal (scenario.toml `order_excludes` names the one racy type);
  * each side received the chunks it asked for (13 x 13 = 169) apart from a small ratio still in flight at the end.
Exit status 0 pass, 1 differences, 3 the harness could not run here (no install, no server slot or memory, or a client
did not produce a report because the server was missing: BLOCKED).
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
ENGINE_DIR = engine_dir("net_session")
EXIT_PASS, EXIT_DIFFERENT, EXIT_BLOCKED = 0, 1, 3


def settings():
    return tomllib.loads((HERE / "scenario.toml").read_text())["compare"]


def compare_reports(rust, python, cfg):
    """Differences as readable lines (empty: the sessions agree) and a one-line summary."""
    problems = []
    for report in (rust, python):
        name = report.get("client", "?")
        if not report.get("reached_world") or report.get("phase") != "in_world":
            problems.append(f"{name}: did not reach the world (phase {report.get('phase')}, closed {report.get('closed')})")
        if report.get("denied"):
            problems.append(f"{name}: login refused: {report['denied']}")
        packets, transport = report.get("packets", {}), report.get("transport", {})
        if packets.get("failed"):
            problems.append(f"{name}: {packets['failed']} decode errors")
        if transport.get("bad_datagrams") or transport.get("bad_messages"):
            problems.append(f"{name}: {transport.get('bad_datagrams')} bad datagrams, {transport.get('bad_messages')} bad messages")
    if problems:
        return problems, "a session did not complete"
    problems += compare_server_facts(rust, python)
    problems += compare_packets(rust, python, cfg)
    problems += compare_chunks(rust, python, cfg)
    summary = (f"rust {rust['packets']['total']} packets, python {python['packets']['total']}; "
               f"{len(cfg['deterministic_s2c'])} deterministic packet types and {len(rust['data_sets'])} data sets equal, 0 decode errors; chunks "
               f"{rust['chunks']['loaded']}/{rust['chunks']['requested']} vs {python['chunks']['loaded']}/{python['chunks']['requested']}")
    return problems, summary


def compare_server_facts(rust, python):
    problems = []
    if rust["regions"] != python["regions"]:
        problems.append(f"spawn regions: rust {rust['regions']} python {python['regions']}")
    for key in ("map", "max_players", "options", "mods"):
        a, b = (rust["details"] or {}).get(key), (python["details"] or {}).get(key)
        if a != b:
            problems.append(f"connection details {key}: rust {a} python {b}")
    return problems


def compare_packets(rust, python, cfg):
    problems = []
    types = [str(t) for t in cfg["deterministic_s2c"]]
    if cfg.get("deterministic_download_parts"):
        problems += compare_data_sets(rust, python, cfg)
    a, b = rust["packets"]["by_type"], python["packets"]["by_type"]
    for t in types:
        if a.get(t, 0) != b.get(t, 0):
            problems.append(f"packets of type {t}: rust {a.get(t, 0)} python {b.get(t, 0)}")
    ordered = [t for t in types if int(t) not in cfg.get("order_excludes", [])]
    order = lambda report: [t for t in report["packets"]["first_order"] if str(t) in ordered]  # noqa: E731
    if order(rust) != order(python):
        problems.append(f"first-appearance order: rust {order(rust)} python {order(python)}")
    return problems


def compare_data_sets(rust, python, cfg):
    """Data sets 1 to 5 must be the same size; set 0 (the connection details) within a small tolerance."""
    problems = []
    a, b = rust["data_sets"], python["data_sets"]
    for key in sorted(set(a) | set(b)):
        x, y = a.get(key), b.get(key)
        tolerance = cfg["connection_details_tolerance"] if key == "0" else 0
        if x is None or y is None or abs(x - y) > tolerance * max(x, y):
            problems.append(f"data set {key} bytes: rust {x} python {y}")
    return problems


def compare_chunks(rust, python, cfg):
    problems = []
    for report in (rust, python):
        chunks = report["chunks"]
        if chunks["requested"] < cfg["chunks_requested"]:
            problems.append(f"{report['client']}: asked for {chunks['requested']} chunks, expected {cfg['chunks_requested']}")
        elif chunks["loaded"] < cfg["chunks_complete_ratio"] * chunks["requested"]:
            problems.append(f"{report['client']}: only {chunks['loaded']} of {chunks['requested']} chunks arrived")
    return problems


def load(directory: Path):
    """The two reports, or (None, reason, blocked) when there is nothing to compare. `blocked` is true when the harness
    could not run here (no install, guard timeout, no meta file from the driver) and false when the server ran and a client
    still wrote no report (that is a failure of the client)."""
    blocked = directory / "blocked.json"
    if blocked.exists():
        return None, json.loads(blocked.read_text())["reason"], True
    reports = []
    for name in ("rust", "python"):
        path = directory / f"{name}.json"
        if not path.exists():
            ran = (directory / "meta.json").exists()
            codes = json.loads((directory / "meta.json").read_text()).get("clients", {}) if ran else {}
            reason = f"{path.name} is missing: the {name} client wrote no report (exit code {codes.get(name)}); see {directory}"
            return None, reason, not ran
        reports.append(json.loads(path.read_text()))
    return reports, None, False


def self_test():
    cfg = {"deterministic_s2c": [117, 4], "deterministic_download_parts": False, "chunks_requested": 169,
           "chunks_complete_ratio": 0.97, "connection_details_tolerance": 0.05}

    def report(client, **over):
        base = {"client": client, "reached_world": True, "phase": "in_world", "denied": None, "regions": ["A", "B"], "data_sets": {"0": 1000, "1": 50},
                "details": {"map": "m", "max_players": 32, "options": 137, "mods": 0},
                "packets": {"total": 10, "by_type": {"117": 2, "4": 1, "43": 155}, "first_order": [117, 43, 4], "failed": 0},
                "transport": {"bad_datagrams": 0, "bad_messages": 0}, "chunks": {"requested": 169, "loaded": 169}}
        base.update(over)
        return base

    assert compare_reports(report("rust"), report("python"), cfg)[0] == []
    assert compare_reports(report("rust"), report("python", regions=["A"]), cfg)[0]
    worse = report("rust", packets={"total": 10, "by_type": {"117": 2, "4": 2, "43": 155}, "first_order": [117, 43, 4], "failed": 0})
    assert "packets of type 4" in compare_reports(worse, report("python"), cfg)[0][0]
    swapped = report("rust", packets={"total": 10, "by_type": {"117": 2, "4": 1, "43": 155}, "first_order": [4, 117, 43], "failed": 0})
    assert "order" in compare_reports(swapped, report("python"), cfg)[0][0]
    errors = report("python", packets={"total": 10, "by_type": {}, "first_order": [], "failed": 1})
    assert "decode errors" in compare_reports(report("rust"), errors, cfg)[0][0]
    short = report("rust", chunks={"requested": 169, "loaded": 100})
    assert "chunks arrived" in compare_reports(short, report("python"), cfg)[0][0]
    sets = dict(deterministic_download_parts=True)
    assert compare_reports(report("rust"), report("python"), {**cfg, **sets})[0] == []
    near = report("rust", data_sets={"0": 1030, "1": 50})
    assert compare_reports(near, report("python"), {**cfg, **sets})[0] == []
    far = report("rust", data_sets={"0": 1000, "1": 51})
    assert "data set 1" in compare_reports(far, report("python"), {**cfg, **sets})[0][0]
    print("self-test ok")
    return EXIT_PASS


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--engine-dir", type=Path, default=ENGINE_DIR)
    ap.add_argument("--show", type=int, default=20)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    reports, reason, blocked = load(args.engine_dir)
    if reports is None:
        print(f"{'blocked' if blocked else 'FAIL'}: {reason}")
        print(f"result: {'BLOCKED' if blocked else 'FAIL'}: {reason}")
        return EXIT_BLOCKED if blocked else EXIT_DIFFERENT
    problems, summary = compare_reports(*reports, settings())
    write_verdict(args.engine_dir, "net_session", problems)
    for line in problems[:args.show]:
        print("DIFF", line)
    print(f"result: {'FAIL: ' + str(len(problems)) + ' differences' if problems else summary}")
    return EXIT_DIFFERENT if problems else EXIT_PASS


if __name__ == "__main__":
    sys.exit(main())
