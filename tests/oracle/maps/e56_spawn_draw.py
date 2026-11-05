#!/usr/bin/env python3
"""Experiment E56 (spec map-extras S4): create N bot players against a stock server and write the spawn point each gets
(JSON lines). Start a server first (for example `python3 tools/protocol/capture.py --serve-only --server-port 27470
--proxy-port 27472`, or `tools/oracle/run.py --scenario smoke --server-ini SpawnPoint=...` for the option cases) and pass
the port the bots connect to. Usage: e56_spawn_draw.py PORT N OUT.jsonl [REGION [PROFESSION]]. Our own code, stdlib only."""
import json, sys, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools" / "protocol"))
from bot import Bot  # noqa: E402


def main():
    port, count, out = int(sys.argv[1]), int(sys.argv[2]), open(sys.argv[3], "a")
    region = sys.argv[4] if len(sys.argv) > 4 else "Muldraugh, KY"
    profession = sys.argv[5] if len(sys.argv) > 5 else "base:unemployed"
    stamp = int(time.time()) % 100000
    for i in range(count):
        name = f"sp{stamp}x{i}"
        try:
            bot = Bot("127.0.0.1", port, name, forename="Sp", surname=str(i), profession=profession, region=region,
                      request_chunks=False, password="pzrpass")
            bot.connect()
            t = time.time()
            while bot.spawn is None and time.time() - t < 30:
                time.sleep(0.2)
            out.write(json.dumps({"i": i, "user": name, "spawn": bot.spawn}) + "\n")
            bot.close()
        except Exception as e:  # noqa: BLE001
            out.write(json.dumps({"i": i, "error": str(e)[:200]}) + "\n")
        out.flush()


if __name__ == "__main__":
    main()
