#!/usr/bin/env python3
"""Picture comparison of our offscreen render with the stock screenshots (harness render_scene), through tools/imgdiff.py.

    python3 tools/parity/render_scene/compare.py [--golden-root DIR] [--engine DIR] [--report-only] [--json OUT]
    python3 tools/parity/render_scene/compare.py --self-test

For every shot of the golden runs listed in scenario.toml ([compare] runs) whose scene has no zombie and a hidden player
(characters are not drawn yet) and was not re-recorded since, `imgdiff.compare` scores our PNG against the stock PNG
(RMSE, SSIM, changed share, grid regions, sidecar positions) and writes its report under
`.local/reports/imgdiff/render_scene/`. Each scene has limits in scenario.toml `[limits.<scene>]`; a shot passes when it is
within them and its sidecar positions equal the stock's (0 px). `--report-only` prints the measurements and applies no
limits (the way the limits were first measured). Exit status 0 only when every selected shot passes. Python 3.11+,
Pillow and numpy (imgdiff's own needs).
"""
import argparse
import collections
import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "tools"))
import imgdiff  # noqa: E402

GOLDEN_ROOT = ROOT / ".local" / "golden" / "screens"
ENGINE_DIR = ROOT / ".local" / "engine" / "render_scene"
REPORT_ROOT = ROOT / ".local" / "reports" / "imgdiff" / "render_scene"
STALE_KEYS = ("name", "x", "y", "z")
POSITION_LIMIT_PX = 0


def load_sidecars(folder):
    found = {}
    for path in sorted(Path(folder).glob("*.json")):
        if path.name != "meta.json" and not path.name.endswith(".squares.json"):
            found[path.stem] = json.loads(path.read_text())
    return found


def scene_of(shot):
    return shot.split("__", 1)[0]


def why_not_compared(gold, ours):
    """None when the shot is compared, else the reason it is not."""
    if ours is None:
        return "no render from our side"
    g, o = gold.get("scene") or {}, ours.get("scene") or {}
    if any(g.get(k) != o.get(k) for k in STALE_KEYS):
        return "stale golden (scene file changed since the run)"
    if gold.get("zombies_in_world"):
        return "zombies in the scene"
    if g.get("player") == "visible":
        return "player drawn"
    return None


def limits_for(table, scene):
    return dict(table.get(scene) or {})


def run(golden_root, engine, runs, limits, report_only):
    engine_shots = load_sidecars(engine)
    rows, skipped, failures = [], collections.Counter(), []
    for run_id in runs:
        for shot, gold in load_sidecars(Path(golden_root) / run_id).items():
            reason = why_not_compared(gold, engine_shots.get(shot))
            if reason:
                skipped[reason] += 1
                if reason == "no render from our side":
                    failures.append((f"{run_id}/{shot}", reason))
                continue
            scene = scene_of(shot)
            thresholds = {} if report_only else limits_for(limits, scene)
            if not report_only and not thresholds:
                failures.append((f"{run_id}/{shot}", f"no [limits.{scene}] in scenario.toml"))
                continue
            if thresholds:
                thresholds["max_position_delta_px"] = POSITION_LIMIT_PX
            verdict = imgdiff.compare(Path(golden_root) / run_id / f"{shot}.png", Path(engine) / f"{shot}.png",
                                      out_root=REPORT_ROOT, run_id=f"{run_id}_{shot}", thresholds=thresholds)
            if verdict.get("pass_") is False:
                bad = [f"{c['name']} {c['value']:.4g} (limit {c['limit']})" for c in verdict["checks"] if not c["pass"]]
                failures.append((f"{run_id}/{shot}", "; ".join(bad)))
            metrics = verdict["metrics"] or {}
            rows.append({"run": run_id, "shot": shot, "scene": scene, "rmse": metrics.get("rmse_percent"),
                         "ssim": metrics.get("ssim"), "changed": metrics.get("changed_percent"),
                         "positions_max_px": ((verdict.get("positions") or {}).get("max_distance_px")),
                         "report": verdict.get("report")})
    return rows, skipped, failures


def summarize(rows):
    by_scene = collections.OrderedDict()
    for r in rows:
        by_scene.setdefault((r["run"], r["scene"]), []).append(r)
    lines = []
    for (run_id, scene), group in by_scene.items():
        rmse, ssim = [g["rmse"] for g in group], [g["ssim"] for g in group]
        lines.append(f"{run_id}/{scene:18s} {len(group):3d} shots  rmse {min(rmse):5.2f}..{max(rmse):5.2f} %  "
                     f"ssim {min(ssim):.3f}..{max(ssim):.3f}")
    return lines


def self_test():
    gold = {"scene": {"name": "s", "x": 1, "y": 2, "z": 0, "player": "hidden"}, "zombies_in_world": 0}
    ours = {"scene": {"name": "s", "x": 1, "y": 2, "z": 0}}
    assert why_not_compared(gold, ours) is None
    assert why_not_compared(gold, None) == "no render from our side"
    assert "stale" in why_not_compared(gold, {"scene": {"name": "s", "x": 9, "y": 2, "z": 0}})
    assert why_not_compared({**gold, "zombies_in_world": 1}, ours) == "zombies in the scene"
    assert why_not_compared({"scene": {**gold["scene"], "player": "visible"}}, ours) == "player drawn"
    assert scene_of("r_cam__base") == "r_cam" and scene_of("r_doorway") == "r_doorway"
    print("self-test ok")
    return 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--golden-root", default=str(GOLDEN_ROOT))
    parser.add_argument("--engine", default=str(ENGINE_DIR))
    parser.add_argument("--report-only", action="store_true", help="measure, apply no limits")
    parser.add_argument("--json", help="write the rows as JSON")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    table = tomllib.loads((HERE / "scenario.toml").read_text())
    rows, skipped, failures = run(args.golden_root, args.engine, table["compare"]["runs"], table.get("limits", {}),
                                  args.report_only)
    print("\n".join(summarize(rows)))
    print(f"{len(rows)} shots compared; not compared: {dict(skipped)}; reports in {REPORT_ROOT}")
    for label, why in failures[:20]:
        print(f"FAIL {label}: {why}")
    if args.json:
        Path(args.json).write_text(json.dumps({"rows": rows, "skipped": dict(skipped)}, indent=1) + "\n")
    return 1 if failures or not rows else 0


if __name__ == "__main__":
    sys.exit(main())
