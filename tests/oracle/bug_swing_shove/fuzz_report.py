#!/usr/bin/env python3
"""The search for a swing nobody asked for: per fuzz trial (`F_seedNNN`), the clicks (button 1 down and up, the update each was answered at) and the swings (`report.swings_of`), and
which swings have no click behind them.

    python3 tests/oracle/bug_swing_shove/fuzz_report.py RESULT.json [...]

A swing is ORPHAN when its first update is neither within ASK_WINDOW updates after a click's down nor while the button is held down. A click is UNANSWERED when no swing starts
within ASK_WINDOW updates of it or while it is held (the press was refused: the character was not aiming, a swing was going, the melee delay was running).
Updates are trial-relative. The totals line gives clicks, swings, orphans.
"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from report import swings_of  # noqa: E402

ASK_WINDOW = 12


def clicks_of(trial):
    origin = trial.get("start_update") or 0
    downs = [s["answered_update"] - origin for s in trial["steps"] if s["step"][1] == "button" and s["step"][2] == 1 and s["step"][3]]
    ups = [s["answered_update"] - origin for s in trial["steps"] if s["step"][1] == "button" and s["step"][2] == 1 and not s["step"][3]]
    return [(d, next((u for u in ups if u >= d), d)) for d in downs]


def classify(trial):
    origin = trial.get("start_update") or 0
    clicks = clicks_of(trial)
    swings = [s["start"] - origin for s in swings_of(trial["rows"])]
    orphans = [s for s in swings if not any(d <= s <= u + 1 or 0 <= s - d <= ASK_WINDOW for d, u in clicks)]
    unanswered = [(d, u) for d, u in clicks if not any(d <= s <= u + 1 or 0 <= s - d <= ASK_WINDOW for s in swings)]
    return clicks, swings, orphans, unanswered


def main():
    for path in sys.argv[1:]:
        data = json.loads(Path(path).read_text())
        totals = [0, 0, 0]
        print("==", path)
        for trial in data["trials"]:
            if not trial["name"].startswith("F_"):
                continue
            clicks, swings, orphans, unanswered = classify(trial)
            totals[0] += len(clicks)
            totals[1] += len(swings)
            totals[2] += len(orphans)
            mark = "  ORPHAN" if orphans else ""
            print(f"{trial['name']}: clicks {len(clicks)} swings {len(swings)} orphan swings {orphans} unanswered clicks {len(unanswered)}{mark}")
        print(f"totals: clicks {totals[0]}, swings {totals[1]}, orphan swings {totals[2]}")


if __name__ == "__main__":
    main()
