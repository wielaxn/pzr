#!/usr/bin/env python3
"""Judge harness net_stub_client: the stock game client against the replay stub server.

    python3 tools/parity/net_stub_client/compare.py [--engine-dir DIR]
    python3 tools/parity/net_stub_client/compare.py --self-test

Reads client.json (`pzr-net-stub-client/1`, written by drive.py) and server.json (`pzr-net-stub-server/1`, written by the
stub). Passes when the stock client connected, passed the login, entered the game and stayed connected for the hold time,
our oracle mods logged no Lua errors, the client opened no audio stream, the stub logged 0 decode errors and 0 unexpected
packets, and a screenshot was taken. The client packets the stub could not answer are printed (the stub's next work items);
they do not fail the run. Exit status 0 pass, 1 differences, 3 the harness could not run here (BLOCKED).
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
ENGINE_DIR = engine_dir("net_stub_client")
EXIT_PASS, EXIT_DIFFERENT, EXIT_BLOCKED = 0, 1, 3


def scenario():
    return tomllib.loads((HERE / "scenario.toml").read_text())


def judge(client, server, cfg):
    """Problems as readable lines (empty: pass) and a one-line summary."""
    session, compare = cfg["session"], cfg["compare"]
    problems = []
    if not client.get("connected"):
        problems.append("the client never reported Connected")
    if not client.get("login_passed"):
        problems.append("the client did not finish loading after the login")
    if compare["require_in_game"] and not client.get("in_game"):
        problems.append("the client did not reach the game")
    if client.get("connected_in_game_s", 0) < session["hold_s"]:
        problems.append(f"the client stayed {client.get('connected_in_game_s')} s in the game, need {session['hold_s']}")
    if client.get("client_exited") is not None:
        problems.append(f"the client exited ({client['client_exited']})")
    if (client.get("lua_errors") or 0) > compare["max_lua_errors"]:
        problems.append(f"{client['lua_errors']} Lua errors from our mods: {client.get('lua_error_samples')}")
    if client.get("audio_streams_seen"):
        problems.append(f"the client opened audio streams: {client['audio_streams_seen']}")
    if not client.get("shots"):
        problems.append("no screenshot was taken")
    if server.get("decode_errors"):
        problems.append(f"server: {server['decode_errors']} decode errors")
    if server.get("unexpected_total"):
        problems.append(f"server: {server['unexpected_total']} unexpected packets: {server.get('unexpected')}")
    if server.get("entered_world") != 1:
        problems.append(f"server: {server.get('entered_world')} players entered the world, expected 1")
    unanswered = server.get("unanswered", {})
    listed = ", ".join(f"{t} x{n}" for t, n in sorted(unanswered.items(), key=lambda kv: int(kv[0])))
    summary = (f"connected {client.get('connected')}, in game {client.get('in_game')} for {client.get('connected_in_game_s')} s, "
               f"Lua errors {client.get('lua_errors')}, server decode errors {server.get('decode_errors')}, unexpected "
               f"{server.get('unexpected_total')}; unanswered client packets: {listed or 'none'}")
    return problems, summary


def run(engine_dir: Path):
    if (engine_dir / "blocked.json").exists():
        print("BLOCKED: " + json.loads((engine_dir / "blocked.json").read_text())["reason"])
        return EXIT_BLOCKED
    try:
        client = json.loads((engine_dir / "client.json").read_text())
        server = json.loads((engine_dir / "server.json").read_text())
    except (OSError, ValueError) as e:
        print(f"FAIL: a report is missing ({e}); the probe did not finish")
        return EXIT_DIFFERENT
    problems, summary = judge(client, server, scenario())
    write_verdict(engine_dir, "net_stub_client", problems)
    if problems:
        print("FAIL: " + summary)
        for line in problems:
            print("  - " + line)
        return EXIT_DIFFERENT
    print("PASS: " + summary)
    return EXIT_PASS


def self_test():
    cfg = scenario()
    client = {"connected": True, "login_passed": True, "in_game": True, "connected_in_game_s": 60.1, "client_exited": None,
              "lua_errors": 0, "audio_streams_seen": [], "shots": ["shot_final.png"]}
    server = {"decode_errors": 0, "unexpected_total": 0, "entered_world": 1, "unanswered": {"297": 20, "198": 2}}
    problems, summary = judge(client, server, cfg)
    assert problems == [] and "297 x20" in summary, (problems, summary)
    assert any("stayed" in p for p in judge(dict(client, connected_in_game_s=12), server, cfg)[0])
    assert any("Lua errors" in p for p in judge(dict(client, lua_errors=2), server, cfg)[0])
    assert any("unexpected" in p for p in judge(client, dict(server, unexpected_total=1), cfg)[0])
    assert any("did not reach the game" in p for p in judge(dict(client, in_game=False), server, cfg)[0])
    assert any("audio" in p for p in judge(dict(client, audio_streams_seen=[["sink-input", "3"]]), server, cfg)[0])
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
