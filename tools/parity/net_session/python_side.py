#!/usr/bin/env python3
"""The Python bot's side of harness net_session: log the bot into a server, stay in the world for a few seconds and write
the same JSON report as the Rust probe (`crates/plugins/runtime/net/examples/probe`). Standard library only.

    python3 tools/parity/net_session/python_side.py --port 27650 --user pyplayer --world-seconds 20 --out report.json
"""
import argparse
import json
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
import packets as P  # noqa: E402
from bot import Bot, BotError  # noqa: E402

FORMAT = "pzr-net-session/1"
PHASE_NAMES = {"new": "connecting", "connecting": "connecting", "login": "login", "queued": "downloading",
               "in_world": "in_world", "denied": "denied", "kicked": "kicked", "closed": "closed"}


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--host", default="127.0.0.1")
    ap.add_argument("--port", type=int, required=True)
    ap.add_argument("--user", required=True)
    ap.add_argument("--password")
    ap.add_argument("--world-seconds", type=float, default=20.0)
    ap.add_argument("--login-timeout", type=float, default=120.0)
    ap.add_argument("--forename", default="Bot")
    ap.add_argument("--surname", default="Walker")
    ap.add_argument("--female", action="store_true")
    ap.add_argument("--out")
    a = ap.parse_args()
    password = a.password if a.password is not None else a.user + "pw"
    bot = Bot(a.host, a.port, a.user, password, forename=a.forename, surname=a.surname, female=a.female)
    first_order, statuses = [], {"full": 0, "partial": 0, "none": 0, "error": 0}
    original = bot.link.on_game

    def tapped(type_id, body):
        if type_id not in first_order:
            first_order.append(type_id)
        statuses[P.decode_body("s2c", type_id, bytes(body))[1]] += 1
        original(type_id, body)

    bot.link.on_game = tapped
    error = None
    started = time.monotonic()
    try:
        bot.connect(timeout=a.login_timeout)
        bot.sleep(a.world_seconds)
    except BotError as e:
        error = str(e)
    report = summarise(bot, first_order, statuses, error, time.monotonic() - started)
    bot.close()
    text = json.dumps(report, indent=2) + "\n"
    if a.out:
        Path(a.out).write_text(text)
    else:
        print(text)
    return 0


def summarise(bot, first_order, statuses, error, seconds):
    details = bot.details
    stats = bot.link.stats
    return {
        "format": FORMAT, "client": "python", "user": bot.user,
        "phase": PHASE_NAMES.get(bot.phase, bot.phase), "reached_world": bot.online_id is not None,
        "regions": [r["name"] for r in bot.regions],
        "data_sets": {str(k): v["got"] for k, v in sorted(bot.downloads.items())},
        "details": None if details is None else {"map": details["map"], "max_players": details["max_players"],
                                                 "options": len(details["options"]), "start": details["start"],
                                                 "mods": len(details["mods"])},
        "spawn": list(bot.spawn) if bot.spawn else None, "online_id": bot.online_id,
        "packets": {"total": sum(bot.counts.values()), "by_type": {str(k): v for k, v in sorted(bot.counts.items())},
                    "first_order": first_order, "full": statuses["full"], "partial": statuses["partial"],
                    "no_codec": statuses["none"], "failed": statuses["error"]},
        "chunks": {"requested": bot.next_request, "loaded": len(bot.chunks_loaded), "retried": bot.chunk_retries,
                   "bytes": bot.chunk_bytes},
        "transport": {"datagrams_in": stats["datagrams_in"], "datagrams_out": stats["datagrams_out"],
                      "resends": stats["resends"], "duplicates": stats["duplicates"],
                      "bad_datagrams": stats["bad"], "bad_messages": 0},
        "denied": bot.denied, "closed": error or bot.closed_reason, "seconds": round(seconds, 1),
    }


if __name__ == "__main__":
    sys.exit(main())
