#!/usr/bin/env python3
"""Compares the credits screen of the engine with the recorded runs of the stock client (harness ui_credits; interface step U6 part).

    python3 tools/parity/ui_credits/compare.py --engine DIR [--ui-runs DIR]
    python3 tools/parity/ui_credits/compare.py --self-test

DIR is the folder `ui_input_probe` wrote (README): `mod_output.jsonl` in the format of the stock probe mod, with the rows of the probes
`D_credits_scroll.lua` and `D_credits_translators.lua`. The stock side is the newest recorded run under `.local/ui` (never committed) that holds each
script. What is compared, all exactly:

1. the credits lists (groups, roles, names, logos, constant names, ordinals, the translators of the language in force, the translators of every language);
2. the shape of the translator calls (what the Lua may do with their answers);
3. the screen when it opens: size of the text, number of lines, scroll height, and the fields of the screen, the text panel and the three buttons
   (the fade value and element numbers aside);
4. the scroll over time, aligned on the end of the fade: the fade ramp, the frames before the scroll starts, the scroll position every frame;
5. what each control does to the scroll (pause, the speed button three times round, the wheel, keys, a click outside): the button titles and the
   scroll step per frame once the control has settled;
6. the end of the text: the scroll stops at the same last position and stays there;
7. the way out (Escape): the roots, the screen hidden, the fade at zero.

Frame numbers and clock times are not compared: the stock's frames are wall time and its input comes through another process. Exit status 0: no
difference; 1: differences; 3: engine files or stock runs missing (blocked). Python 3.11+, standard library only.
"""
import argparse
import json
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
BLOCKED = 3
SCROLL_SCRIPT = "D_credits_scroll.lua"
TRANSLATORS_SCRIPT = "D_credits_translators.lua"
# Fields that differ between two runs for reasons that are not the screen's: element numbers and the fade value (a frame earlier or later).
IGNORED_FIELDS = {"ID", "currentAlpha", "contentTransparency"}
# The fade ends when the screen is fully opaque; both runs are aligned on the first row at or above this value.
FADE_ALIGN_ALPHA = 0.5
# Rows before and after the alignment row that are compared.
ALIGN_BEFORE = 40
ALIGN_AFTER = 120
# The sample rows at the end of a control's watch that are looked at for the scroll step.
SETTLED_ROWS = 3
SAMPLE_STEP_FRAMES = 5
SCROLL_CONTROLS = (
    "pause", "unpause", "speed1", "speed2", "speed3", "speed4", "speed5", "wheel_up", "wheel_down",
    "key_space", "key_p", "key_Return", "key_Left", "key_Right", "key_Tab", "click_outside", "speed_back_to_forward",
)
END_ROWS_COMPARED = 20


def read_run(path):
    """{script: [(tag, frame, data)]} of one mod_output.jsonl."""
    rows, current = {}, None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        row = json.loads(line)
        kind = row.get("kind")
        if kind == "script_start":
            current = row["script"]
            rows[current] = []
        elif kind == "probe" and current:
            rows[current].append((row["tag"], row.get("f"), row["d"]))
        elif kind == "script_end":
            current = None
    return rows


def run_stamp(folder):
    """The time part of a run folder's name (`label-20261111T203809Z-cc69e7`): newest sorts last whatever the label."""
    return folder.name.split("-", 1)[-1]


def newest_stock_run(runs_dir, script):
    for folder in sorted(Path(runs_dir).glob("*"), key=run_stamp, reverse=True):
        output = folder / "mod_output.jsonl"
        if output.is_file() and script in read_run(output):
            return read_run(output)[script]
    return None


def by_tag(rows):
    found = {}
    for tag, _, data in rows:
        found.setdefault(tag, []).append(data)
    return found


def snapshot_fields(snapshot):
    """The snapshot without the fields that are not the screen's."""
    return {key: ({k: v for k, v in value.items() if k not in IGNORED_FIELDS} if isinstance(value, dict) else value)
            for key, value in snapshot.items() if key not in IGNORED_FIELDS}


def alpha_of(snapshot):
    return snapshot["screen"].get("currentAlpha", 0)


def compare_equal(label, ours, stock, differences):
    if ours != stock:
        differences.append(f"{label}: engine {short(ours)} against stock {short(stock)}")


def short(value, limit=160):
    text = json.dumps(value, ensure_ascii=False, sort_keys=True)
    return text if len(text) <= limit else text[:limit] + "..."


def compare_data(ours, stock, differences):
    ours_data, stock_data = by_tag(ours).get("data"), by_tag(stock).get("data")
    if not ours_data or not stock_data:
        differences.append("the data row is missing")
        return
    compare_equal("data.translators", ours_data[0]["translators"], stock_data[0]["translators"], differences)
    compare_equal("data.translatorsByLanguage", ours_data[0]["translatorsByLanguage"], stock_data[0]["translatorsByLanguage"], differences)
    compare_equal("data.group count", len(ours_data[0]["groups"]), len(stock_data[0]["groups"]), differences)
    for number, (mine, theirs) in enumerate(zip(ours_data[0]["groups"], stock_data[0]["groups"])):
        compare_equal(f"data.groups[{number}]", mine, theirs, differences)


def compare_opened(ours, stock, differences):
    ours_row, stock_row = by_tag(ours).get("opened"), by_tag(stock).get("opened")
    if not ours_row or not stock_row:
        differences.append("the opened row is missing")
        return
    compare_equal("opened", snapshot_fields({k: v for k, v in ours_row[0]["snapshot"].items()}),
                  snapshot_fields({k: v for k, v in stock_row[0]["snapshot"].items()}), differences)


def dense_rows(rows):
    return [data["snapshot"] for tag, _, data in rows if tag == "dense"]


def aligned(rows):
    """The dense rows from ALIGN_BEFORE before the first row that is at least FADE_ALIGN_ALPHA opaque, to ALIGN_AFTER after it."""
    dense = dense_rows(rows)
    start = next((i for i, snapshot in enumerate(dense) if alpha_of(snapshot) >= FADE_ALIGN_ALPHA), None)
    if start is None:
        return None
    return dense[max(0, start - ALIGN_BEFORE):start + ALIGN_AFTER], start - max(0, start - ALIGN_BEFORE)


def compare_scroll_over_time(ours, stock, differences):
    mine, theirs = aligned(ours), aligned(stock)
    if mine is None or theirs is None:
        differences.append("no dense rows reach the end of the fade")
        return
    (mine_rows, mine_at), (theirs_rows, theirs_at) = mine, theirs
    compare_equal("scroll: frames from the first row to the half-opaque row", mine_at, theirs_at, differences)
    first = min(mine_at, theirs_at)
    pairs = zip(mine_rows[mine_at - first:], theirs_rows[theirs_at - first:])
    for step, (a, b) in enumerate(pairs):
        if (round(alpha_of(a), 6), a["richScroll"]) != (round(alpha_of(b), 6), b["richScroll"]):
            differences.append(f"scroll: row {step} after the alignment: engine fade {alpha_of(a):.4f} scroll {a['richScroll']} "
                               f"against stock fade {alpha_of(b):.4f} scroll {b['richScroll']}")
            break
    first_scroll = lambda rows: next((i for i, s in enumerate(rows) if s["richScroll"] < 0), None)
    compare_equal("scroll: rows from the half-opaque row to the first movement",
                  (first_scroll(mine_rows) or 0) - mine_at, (first_scroll(theirs_rows) or 0) - theirs_at, differences)


def settled_state(rows, control):
    """(pause title, speed title, scroll step per frame) once the control has settled."""
    samples = [data["snapshot"] for tag, _, data in rows if tag == f"{control}_after"]
    if len(samples) < SETTLED_ROWS + 1:
        return None
    last = samples[-SETTLED_ROWS - 1:]
    steps = {(b["richScroll"] - a["richScroll"]) / SAMPLE_STEP_FRAMES for a, b in zip(last, last[1:])}
    return {"pause": last[-1]["pause"].get("title"), "speed": last[-1]["speed"].get("title"), "steps": sorted(steps)}


def compare_controls(ours, stock, differences):
    for control in SCROLL_CONTROLS:
        mine, theirs = settled_state(ours, control), settled_state(stock, control)
        if mine is None or theirs is None:
            differences.append(f"control {control}: rows missing (engine {mine is not None}, stock {theirs is not None})")
            continue
        compare_equal(f"control {control}", mine, theirs, differences)


def compare_end(ours, stock, differences):
    def tail(rows):
        return [(s["richScroll"], s["richScrollHeight"]) for tag, _, d in rows if tag == "near_end" for s in [d["snapshot"]]][-END_ROWS_COMPARED:]
    compare_equal("end of the text: last positions", tail(ours), tail(stock), differences)


def compare_escape(ours, stock, differences):
    mine, theirs = by_tag(ours).get("after_escape"), by_tag(stock).get("after_escape")
    compare_equal("after Escape", mine, theirs, differences)
    mine_end, theirs_end = by_tag(ours).get("end_of_run"), by_tag(stock).get("end_of_run")
    if mine_end and theirs_end:
        compare_equal("end of run", {k: snapshot_fields(mine_end[0]["snapshot"]).get(k) for k in ("visible", "pause", "speed", "screen")},
                      {k: snapshot_fields(theirs_end[0]["snapshot"]).get(k) for k in ("visible", "pause", "speed", "screen")}, differences)


def compare_translator_shape(ours, stock, differences):
    mine, theirs = by_tag(ours).get("shape"), by_tag(stock).get("shape")
    compare_equal("translator calls: shape", mine, theirs, differences)
    compare_equal("translator calls: groups", by_tag(ours).get("groups"), by_tag(stock).get("groups"), differences)


def compare(engine_rows, scroll_stock, translators_stock):
    differences = []
    scroll_ours, translators_ours = engine_rows.get(SCROLL_SCRIPT), engine_rows.get(TRANSLATORS_SCRIPT)
    if scroll_ours is None or translators_ours is None:
        return ["the engine run lacks a script"]
    compare_data(scroll_ours, scroll_stock, differences)
    compare_translator_shape(translators_ours, translators_stock, differences)
    compare_opened(scroll_ours, scroll_stock, differences)
    compare_scroll_over_time(scroll_ours, scroll_stock, differences)
    compare_controls(scroll_ours, scroll_stock, differences)
    compare_end(scroll_ours, scroll_stock, differences)
    compare_escape(scroll_ours, scroll_stock, differences)
    return differences


def snapshot_row(tag, i, scroll, alpha, pause="Pause", speed=">"):
    return (tag, 0, {"i": i, "snapshot": {"visible": True, "screen": {"currentAlpha": alpha}, "richScroll": scroll, "richScrollHeight": 1000,
                                           "pause": {"title": pause}, "speed": {"title": speed}}})


def self_test():
    ours = [snapshot_row("dense", i, 0 if i < 60 else -(i - 59), min(1.0, 0.05 + i * 0.01)) for i in range(1, 200)]
    stock = [snapshot_row("dense", i, 0 if i < 59 else -(i - 58), min(1.0, 0.06 + i * 0.01)) for i in range(1, 200)]
    differences = []
    compare_scroll_over_time(ours, stock, differences)
    assert differences == [], differences
    slower = [snapshot_row("dense", i, 0 if i < 60 else -(i - 59) * 2, min(1.0, 0.05 + i * 0.01)) for i in range(1, 200)]
    differences = []
    compare_scroll_over_time(slower, stock, differences)
    assert differences, "a faster scroll is a difference"
    rows = [snapshot_row("pause_after", i, -10 - 5 * i, 1.0, "Resume") for i in range(1, 9)]
    assert settled_state(rows, "pause")["steps"] == [-1.0] and settled_state(rows, "pause")["pause"] == "Resume"
    print("self-test passed")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--engine", type=Path)
    parser.add_argument("--ui-runs", type=Path, default=ROOT / ".local" / "ui")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    if args.engine is None:
        parser.error("--engine DIR is needed")
    output = args.engine / "mod_output.jsonl"
    if not output.is_file():
        print(f"blocked: {output} is missing")
        return BLOCKED
    scroll_stock = newest_stock_run(args.ui_runs, SCROLL_SCRIPT)
    translators_stock = newest_stock_run(args.ui_runs, TRANSLATORS_SCRIPT)
    if scroll_stock is None or translators_stock is None:
        print(f"blocked: no recorded stock run of {SCROLL_SCRIPT} and {TRANSLATORS_SCRIPT} under {args.ui_runs}")
        return BLOCKED
    differences = compare(read_run(output), scroll_stock, translators_stock)
    for difference in differences:
        print("DIFF", difference)
    print(f"{len(differences)} differences" if differences else "ui_credits: the credits screen matches the stock")
    return 1 if differences else 0


if __name__ == "__main__":
    sys.exit(main())
