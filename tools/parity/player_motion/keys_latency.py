#!/usr/bin/env python3
"""How late real key events land compared with the update-exact input of the replay (the gap list of docs/parity/oracle.md).

    python3 tools/parity/player_motion/keys_latency.py .local/golden/player_motion/<set>

For each `keysmode_<base>` scenario (the same script through xdotool key events, fired at the update the script says, not waited for) and its
`<base>` twin (update-exact input) in the folder: the update at which the player starts to move (speed above 0.3 squares a second) in each, and
the update at which it stops after the last release; the difference is the delay of the key path in updates. Repeated runs give its spread."""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import logs  # noqa: E402

MOVING = 0.3


def first_moving(records, start=0):
    return next((r["su"] for r in records if r["su"] >= start and r["speed"] > MOVING), None)


def first_still(records, start):
    return next((r["su"] for r in records if r["su"] >= start and r["speed"] < MOVING), None)


def runs(folder, name):
    return sorted(folder.glob(f"{name}.jsonl")) + sorted(folder.glob(f"{name}@*.jsonl"))


def main():
    folder = Path(sys.argv[1])
    for keys_path in sorted(folder.glob("keysmode_*.jsonl")):
        if "@" in keys_path.stem:
            continue
        base = keys_path.stem.removeprefix("keysmode_")
        keyed = [logs.load(p)[1] for p in runs(folder, keys_path.stem)]
        exact = [logs.load(p)[1] for p in runs(folder, base)]
        if not exact:
            print(f"{base}: no update-exact twin in {folder}")
            continue
        onset = [first_moving(r) for r in keyed]
        onset0 = [first_moving(r) for r in exact]
        print(f"{base}: start of movement, update-exact {onset0}, real keys {onset}  (delay {[a - b for a, b in zip(onset, onset0) if a is not None and b is not None]} updates)")
        end_keyed = [first_still(r, 20) for r in keyed]
        end_exact = [first_still(r, 20) for r in exact]
        print(f"    standing again, update-exact {end_exact}, real keys {end_keyed}")


if __name__ == "__main__":
    main()
