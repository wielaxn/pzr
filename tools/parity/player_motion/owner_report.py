#!/usr/bin/env python3
"""A recorded run (a person's hands in our window client) replayed update by update on the stock and on ours: where the three logs first part and by how much.

    python3 tools/parity/player_motion/owner_report.py --stock .local/golden/player_motion/owner-a --ours .local/owner-replay/ours-a [--scenarios owner_arm,owner_adadad2]
    python3 tools/parity/player_motion/owner_report.py ... --detail owner_arm --range 486:500          # one scenario per update, the three logs side by side
    python3 tools/parity/player_motion/owner_report.py ... --window owner_arm=905:945                  # an extra window to size (the moments of the log are found by themselves)

The three logs of a scenario (`recording_script.py` makes the scripts both sides play from the recording):
  original   the recording itself (our live window client, the person's keys and pointer), update n = script update n - 1
  ours       our headless script run of the recording (the same keys per update, the aim direction of the log, no camera)
  stock      the stock's run of the script (auto-walk keys, a real pointer on a hidden display, the wheel by the API), every clean repeat
Pairs compared per update (matrix.py's per-update errors: place, speed, body, facing, twist target, clip weights, clip times, turn flags, live nodes, root motion), each
as first divergence (the first update from which the error stays outside its tolerance for two updates), the largest sustained error, the rms and the updates
outside: ours against the original (what the script run does with the same input: the live client's own path), stock against the original, ours against the stock
(the parity row, with matrix.py's severity and repeatability), and the stock's repeats against its first run (the stock's own noise). Pose rows: the root layer's
total weight (1 minus it is the weight the animator leaves to the previous pose: the leftover; summed over the clips our log lists, the stock's start and stop transition clips are not in it), the other layers' weight, the drawn facing against the body angle of the
original (the renderer's own number; only the original logs it).
Moments of the original: the aim turned off or on, a jump of the twist target of 40 degrees or more in an update while aiming, the first direction key after the aim ended; each is
sized in a window of WINDOW updates round it. Python 3.11+, standard library only."""
import argparse
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import matrix as mx  # noqa: E402
import scripts as sc  # noqa: E402

WINDOW = 15                # updates either side of a moment of the recording
TWIST_JUMP_DEG = 40.0
SHOWN = ("pos", "speed", "body", "facing", "twist", "weight", "cliptime", "flags", "nodes", "root_len", "root_dir")
RECORDING_FILES = {"owner_arm": "arm", "owner_adadad2": "adadad2"}


def original_path(name):
    return sc.RECORDINGS_DIR / f"{sc.RECORDINGS[name]}.jsonl"


HITCH_TF = 0.03            # the matrix's rule (logs.CLEAN_TF): a step whose time multiplier is further than this from 0.5 is a hitch of the real frame time


def hitch_updates(path):
    """The script updates at which a stock run had a frame-time hitch (its animation step was not the 60-a-second one)."""
    out = []
    for line in mx.logs.read_lines(path):
        if line.get("kind") == "update":
            tf = (line.get("anim") or {}).get("frame_multiplier")
            if tf is not None and abs(tf - 0.5) > HITCH_TF:
                out.append(line["su"])
    return out


def usable_updates(path):
    """How many updates of a stock run are before its first hitch (all of them for a clean run)."""
    hitches = hitch_updates(path)
    lines = mx.logs.read_lines(path)
    total = sum(1 for l in lines if l.get("kind") == "update")
    return min(hitches) if hitches else total


def reference_run(folders, name):
    """The stock run to compare against: the one with the longest stretch before its first hitch (the first of equals), None without a run."""
    runs = mx.stock_runs(folders, name)
    return max(runs, key=usable_updates, default=None) if runs else None


def with_pose(records, vocab=None):
    """Adds the pose numbers to each record: rootw (the root layer's total clip weight; 1 minus it is the weight the animator leaves to the previous pose), otherw (the other
    layers' total) and unlogged (the root layer's weight on clips outside `vocab`: the clips our log never lists, such as the start and stop transitions, which are left out of
    rootw and otherw so that the two sides are summed over the same clips)."""
    for r in records:
        layers = r["layers"]
        keep = lambda clips: {c: w for c, w in clips.items() if vocab is None or c in vocab}
        r["rootw"] = sum(keep(layers[0]["clips"]).values()) if layers else 0.0
        r["otherw"] = sum(sum(keep(l["clips"]).values()) for l in layers[1:])
        r["unlogged"] = (sum(layers[0]["clips"].values()) - r["rootw"]) if layers else 0.0
    return records


def our_vocabulary(records):
    return {c for r in records for l in r["layers"] for c in l["clips"]}


def pair_series(a, b, a_is_stock=False, b_is_ours=False):
    """matrix.per_update_errors of two record lists (a: the one called ours there; b: the reference). The root motion is compared only against a stock reference."""
    errs, common = mx.per_update_errors(a, b, a_is_stock, None)
    if b_is_ours:
        errs["root_len"] = [(u, 0.0) for u, _ in errs["root_len"]]
        errs["root_dir"] = [(u, 0.0) for u, _ in errs["root_dir"]]
    return errs, common


def summarize_pair(errs, common, first, last):
    """{variable: dict} over the updates first..last of a pair: first sustained divergence, largest sustained error, rms, updates outside."""
    out = {}
    for v in SHOWN:
        series = [(u, e) for u, e in errs[v] if first <= u <= last]
        if not series:
            continue
        tol = mx.TOLERANCE[v]
        sustain = mx.SUSTAIN if v in mx.CONTINUOUS else 1
        errs_only = [e for _, e in series]
        out[v] = {"first": mx.first_out(series, tol if v in mx.CONTINUOUS else 0, sustain),
                  "max": mx.sustained_max(series) if v in mx.CONTINUOUS else max(errs_only), "peak": max(errs_only), "rms": mx.rms(errs_only),
                  "out": sum(1 for e in errs_only if e > (tol if v in mx.CONTINUOUS else 0)), "tol": tol}
    return out


def pose_pair(a, b, first, last):
    """The pose numbers of two record lists over the updates first..last: the largest difference of the root layer's total weight and of the other layers', and where."""
    A = {r["su"]: r for r in a}
    B = {r["su"]: r for r in b}
    worst_root, worst_other = (0.0, None), (0.0, None)
    for u in sorted(set(A) & set(B)):
        if not first <= u <= last:
            continue
        d = abs(A[u]["rootw"] - B[u]["rootw"])
        worst_root = max(worst_root, (d, u), key=lambda x: x[0])
        d = abs(A[u]["otherw"] - B[u]["otherw"])
        worst_other = max(worst_other, (d, u), key=lambda x: x[0])
    return {"root_weight": worst_root, "other_weight": worst_other}


def moments(original):
    """[(update, text)]: the moments of the recording worth a window."""
    out, previous, aim_ended = [], None, False
    for r in original:
        if previous is not None:
            if r["aim"] != previous["aim"]:
                out.append((r["su"], "aim turned " + ("on" if r["aim"] else "off")))
                aim_ended = not r["aim"]
            if (r["aim"] or previous["aim"]) and r["twist"] is not None and previous["twist"] is not None and mx.degrees_between(r["twist"], previous["twist"]) >= TWIST_JUMP_DEG:
                out.append((r["su"], f"twist target jumped {mx.degrees_between(r['twist'], previous['twist']):.0f} degrees"))
            if aim_ended and set(r["keys"]) & mx.MOVE_KEYS and not set(previous["keys"]) & mx.MOVE_KEYS:
                out.append((r["su"], "first direction key after the aim ended"))
                aim_ended = False
        previous = r
    seen, merged = set(), []
    for u, text in out:
        if not any(abs(u - s) <= 2 for s in seen):
            merged.append((u, text))
        seen.add(u)
    return merged


def fmt(v, unit=""):
    return "-" if v is None else (f"{v:.4f}" if isinstance(v, float) else str(v))


def print_pair(title, summary, pose, out):
    print(f"  {title}", file=out)
    print(f"    {'variable':9} {'first':>6} {'max':>9} {'peak':>9} {'rms':>9} {'out':>5}   tolerance", file=out)
    for v in SHOWN:
        s = summary.get(v)
        if s is None:
            continue
        print(f"    {v:9} {fmt(s['first']):>6} {s['max']:9.4f} {s['peak']:9.4f} {s['rms']:9.4f} {s['out']:5d}   {s['tol']}", file=out)
    print(f"    pose: root layer weight differs by {pose['root_weight'][0]:.3f} (update {pose['root_weight'][1]}), the other layers' by {pose['other_weight'][0]:.3f} (update {pose['other_weight'][1]})", file=out)


def truncated_copy(path, usable, folder):
    """A copy of a stock log cut before its first hitch, its end line saying clean: the stretch matrix.py's gate may use (the matrix takes only clean runs)."""
    folder.mkdir(parents=True, exist_ok=True)
    lines = [l for l in mx.logs.read_lines(path) if l.get("kind") != "update" or l["su"] < usable]
    for l in lines:
        if l.get("kind") == "end":
            l["hitches"] = 0
            l["complete"] = True
    target = folder / f"{path.parent.name}__{path.name}"      # two golden folders may both hold a run of this name
    target.write_text("".join(json.dumps(l) + "\n" for l in lines))
    return target


def upto(records, n):
    return [r for r in records if r["su"] < n]


RECORDING_SKIP = 30      # updates: the recording starts from a fresh game (the idle blend is still rising for about 30 updates), the script runs from a settled idle; the pairs with the recording start here


def gate(name, lines, stock_runs, ours_path, ours_dir, label, out, scratch):
    """matrix.py's verdict of ours against the stock's stretches before their hitches: status, severity and its reasons, repeatability, first divergence."""
    usable = [(r["path"], r["usable"]) for r in stock_runs if r["usable"] >= mx.MIN_UPDATES]
    cut = [truncated_copy(p, n, scratch / label) for p, n in usable]
    if not cut:
        print(f"  gate {label}: no stock stretch of {mx.MIN_UPDATES} updates", file=out)
        return None
    res = mx.compare_scenario(name, lines, cut, ours_path, ours_dir)
    keys = ("status", "severity", "severity_reasons", "repeatability", "first_divergence", "window", "note", "reason")
    print(f"  gate {label} (matrix.py, the stock's stretches before their hitches {[n for _, n in usable]}): status {res['status']}, severity {res.get('severity')}, "
          f"{res.get('severity_reasons')}; repeatability {res.get('repeatability')}; first divergence {res.get('first_divergence')}", file=out)
    for v, s in (res.get("variables") or {}).items():
        if not s["ok"]:
            print(f"      {v:9} first {s['first']} max {s['max']:.4f} (sustained {s.get('max_sustained', 0):.4f}) tolerance {s['tol']:.4f}, the stock's own spread {s['spread']:.4f}", file=out)
    return {k: res.get(k) for k in keys}


def scenario_report(name, folders, ours_dir, stockaim_dir, windows, out, scratch):
    lines = sc.catalog()[name]
    settle = lines[0]["settle"]
    ours_path = ours_dir / f"{name}.jsonl"
    ours = mx.read_run(ours_path, settle)[2]
    vocab = our_vocabulary(ours)
    with_pose(ours, vocab)
    stock_runs = []
    for p in mx.stock_runs(folders, name):
        _, _, recs = mx.read_run(p, settle)
        stock_runs.append({"path": p, "recs": with_pose(recs, vocab), "usable": usable_updates(p), "hitches": hitch_updates(p)})
    stock_runs.sort(key=lambda r: -r["usable"])
    _, _, original = mx.read_run(original_path(name), 0)
    with_pose(original, vocab)
    print(f"=== {name}: {len(original)} updates in the recording; ours {len(ours)}; stock runs {len(stock_runs)} (updates before the first hitch: {[r['usable'] for r in stock_runs]}) ===", file=out)
    result = {"scenario": name, "updates": len(original), "stock_runs": [{"run": f"{r['path'].parent.name}/{r['path'].name}", "usable": r["usable"], "hitches": r["hitches"]} for r in stock_runs], "pairs": {}, "moments": [], "gates": {}}
    pairs = {"ours against the recording (the script run with the same input)": (ours, original, False, True, len(original))}
    if stock_runs:
        ref = stock_runs[0]
        pairs[f"stock ({ref['path'].parent.name}/{ref['path'].name}) against the recording"] = (upto(ref["recs"], ref["usable"]), original, True, True, ref["usable"])
        pairs["ours against the stock reference run"] = (ours, ref["recs"], False, False, ref["usable"])
        if stockaim_dir and (stockaim_dir / f"{name}.jsonl").exists():
            ours_s = with_pose(mx.read_run(stockaim_dir / f"{name}.jsonl", settle)[2], vocab)
            pairs["ours with the stock's own aim against the stock reference run"] = (ours_s, ref["recs"], False, False, ref["usable"])
        for k, other in enumerate(stock_runs[1:], 1):
            limit = min(ref["usable"], other["usable"])
            pairs[f"stock repeat {other['path'].parent.name}/{other['path'].name} against the reference run (the stock's own spread)"] = (upto(other["recs"], limit), ref["recs"], True, False, limit)
    for title, (a, b, a_is_stock, b_is_ours, limit) in pairs.items():
        errs, common = pair_series(upto(a, limit), upto(b, limit), a_is_stock, b_is_ours)
        end = max(common, default=0)
        start = RECORDING_SKIP if "recording" in title else 0
        summary = summarize_pair(errs, common, start, end)
        pose = pose_pair(a, b, start, end)
        print_pair(f"{title}, updates {start}..{end}", summary, pose, out)
        result["pairs"][title] = {"summary": summary, "pose": pose, "errs": errs, "limit": limit}
    print("  moments of the recording and the largest sustained error of each pair in a window round them (an empty cell: the window is past the stock's first hitch):", file=out)
    spots = list(moments(original)) + [((a + b) // 2, f"window {a}:{b}") for a, b in windows.get(name, [])]
    for u, text in spots:
        first, last_u = max(u - WINDOW, 0), u + WINDOW
        for a_b in windows.get(name, []):
            if text == f"window {a_b[0]}:{a_b[1]}":
                first, last_u = a_b
        row = {"update": u, "text": text, "pairs": {}}
        print(f"    update {u} ({text}), window {first}..{last_u}", file=out)
        for title, (a, b, a_is_stock, b_is_ours, limit) in pairs.items():
            if "repeat" in title or first >= limit:
                continue
            summary = summarize_pair(result["pairs"][title]["errs"], None, first, min(last_u, limit - 1))
            pose = pose_pair(a, b, first, min(last_u, limit - 1))
            cells = " ".join(f"{v} {summary[v]['max']:.3f}" for v in ("pos", "body", "facing", "twist", "weight", "nodes") if v in summary)
            print(f"      {title.split(' (')[0][:64]:64} {cells}; leftover {pose['root_weight'][0]:.2f} other-layer {pose['other_weight'][0]:.2f}", file=out)
            row["pairs"][title] = {v: summary[v]["max"] for v in summary} | {"root_weight": pose["root_weight"][0], "other_weight": pose["other_weight"][0]}
        result["moments"].append(row)
    if stock_runs:
        result["gates"]["recording aim"] = gate(name, lines, stock_runs, ours_path, ours_dir, "recording-aim", out, scratch)
        if stockaim_dir and (stockaim_dir / f"{name}.jsonl").exists():
            result["gates"]["stock aim"] = gate(name, lines, stock_runs, stockaim_dir / f"{name}.jsonl", stockaim_dir, "stock-aim", out, scratch)
    print(file=out)
    for r in result["pairs"].values():
        r.pop("errs")
    return result


def detail(name, folders, ours_dir, first, last, out):
    lines = sc.catalog()[name]
    settle = lines[0]["settle"]
    ref = reference_run(folders, name)
    ours_records = mx.read_run(ours_dir / f"{name}.jsonl", settle)[2]
    vocab = our_vocabulary(ours_records)
    stock = {r["su"]: r for r in with_pose(mx.read_run(ref, settle)[2], vocab)} if ref else {}
    _, _, original = mx.read_run(original_path(name), 0)
    original = {r["su"]: r for r in with_pose(original, vocab)}
    ours = {r["su"]: r for r in with_pose(ours_records, vocab)}
    print(f"{name}, updates {first}..{last}: recording | ours | stock; keys aim facing body twist rootw otherw nodes", file=out)
    for u in range(first, last + 1):
        for tag, X in (("rec", original), ("our", ours), ("stk", stock)):
            r = X.get(u)
            if r is None:
                continue
            nodes = [sorted(l["nodes"]) for l in r["layers"]]
            print(f"{u:5} {tag} {r['keys']:4} {'A' if r['aim'] else '-'} fac {r['facing']:7.3f} body {r['body']:7.3f} tw {r['twist'] if r['twist'] is not None else float('nan'):7.1f} "
                  f"w {r['rootw']:.2f}/{r['otherw']:.2f} spd {r['speed']:.2f} {nodes}", file=out)
        print(file=out)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock", action="append", default=[], type=Path, help="a stock golden folder (repeatable)")
    ap.add_argument("--ours", required=True, type=Path, help="the folder of our headless run of the recordings")
    ap.add_argument("--ours-stock-aim", type=Path, help="the folder of our headless run with the aim of the stock's reference run (owner_replay.py makes it)")
    ap.add_argument("--scratch", type=Path, default=ROOT / ".local" / "owner-replay" / "trunc")
    ap.add_argument("--scenarios", default="owner_rec")
    ap.add_argument("--window", action="append", default=[], metavar="NAME=a:b")
    ap.add_argument("--detail")
    ap.add_argument("--range", default="0:40")
    ap.add_argument("--json", type=Path)
    args = ap.parse_args()
    folders = mx.golden_folders(args.stock)
    windows = {}
    for item in args.window:
        name, span = item.split("=")
        windows.setdefault(name, []).append(tuple(int(x) for x in span.split(":")))
    if args.detail:
        first, last = (int(x) for x in args.range.split(":"))
        detail(args.detail, folders, args.ours, first, last, sys.stdout)
        return 0
    results = [scenario_report(n, folders, args.ours, args.ours_stock_aim, windows, sys.stdout, args.scratch) for n in sc.select(args.scenarios)]
    if args.json:
        args.json.write_text(json.dumps(results, indent=1, default=str))
    return 0


if __name__ == "__main__":
    sys.exit(main())
