#!/usr/bin/env python3
"""Report of tests/oracle/player_motion/held_items.lua (spec/sim/held-items.md HI-M1 to HI-M12): per state the animation variables the hands set, the idle and gait
clips, the number of updates the stance blend took, and the pictures: the body mask (the pixels that differ between the frame with the player and the frame with the
player hidden) of each state against the bare one, and the pixels the item adds outside the bare mask (a part of them is the pose change of the stance).

    python3 tests/oracle/player_motion/held_items_report.py RUN_FOLDER [--state TAG] [--sheet OUT.png]

RUN_FOLDER is a `.local/motion/<run>` folder (mod_output.jsonl, shots/) or a scratch profile's `client/Lua` folder plus `--shots DIR`. numpy and Pillow for the pictures.
"""
import argparse
import json
import sys
from pathlib import Path

CROP = (560, 290, 720, 450)       # the character's box at the run's zoom (the road scene of the script), 160 by 160 pixels
THRESHOLD = 30                    # summed channel difference that counts as the body


def load(path):
    path = Path(path)
    f = path / "mod_output.jsonl" if (path / "mod_output.jsonl").exists() else path / "pzr_motion_out.txt"
    return [json.loads(line) for line in f.read_text().splitlines() if line.startswith("{")]


def top_tracks(row, n=3):
    return [t[1] for t in sorted(row["tr"], key=lambda t: -t[3])[:n]]


def blend_updates(rows, tag):
    """Updates until the track set stops changing after the item was put in (the stance blend)."""
    series = [r for r in rows if r.get("ev") == "held_u" and r["tag"] == tag and r["i"] <= 60]
    last = None
    changed = 0
    for r in series:
        key = tuple((t[1], round(t[3], 2)) for t in r["tr"] if t[0] == 0)
        if last is not None and key != last and {t[1] for t in r["tr"]} != {t[1] for t in series[0]["tr"]}:
            changed = r["i"]
        last = key
    return changed


def mask(shots, tag, facing):
    import numpy as np
    from PIL import Image
    a = np.asarray(Image.open(shots / f"{tag}_{facing}.png").convert("RGB")).astype(int)
    b = np.asarray(Image.open(shots / f"{tag}_{facing}_bg.png").convert("RGB")).astype(int)
    return abs(a - b).sum(axis=2) > THRESHOLD


def picture_row(shots, tag, facing, base):
    import numpy as np
    m = mask(shots, tag, facing)
    extra = m & ~base
    ys, xs = np.nonzero(extra)
    box = (int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max())) if len(xs) else None
    return int(m.sum()), int(extra.sum()), box


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--shots")
    ap.add_argument("--state")
    ap.add_argument("--sheet")
    args = ap.parse_args()
    run = Path(args.run)
    rows = load(run)
    shots = Path(args.shots) if args.shots else run / "shots"
    infos = {r["tag"]: r for r in rows if r.get("ev") == "held_info"}
    steady = {r["tag"]: r for r in rows if r.get("ev") == "held_u" and r["i"] == 999}
    gaits = {}
    for r in rows:
        if r.get("ev") == "held_gait" and r["i"] == 40:
            gaits.setdefault(r["tag"], {})[r["gait"]] = r
    errors = [r for r in rows if r.get("ev") in ("held_error", "held_missing") or r.get("kind") == "error"]
    bases = {}
    if shots.exists():
        for f in ("SE", "NW"):
            try:
                bases[f] = mask(shots, "bare", f)
            except Exception:
                pass
    for tag, info in infos.items():
        if args.state and args.state != tag:
            continue
        s = steady.get(tag)
        p, q = info.get("primary"), info.get("secondary")
        line = [f"{tag:22s}", f"primary {p['type'] if p else '-'}", f"secondary {q['type'] if q else '-'}", f"both {info['same']}"]
        if s:
            v = s["vs"]
            line += [f"Weapon={v.get('Weapon', '')!r}", f"RHM={v.get('RightHandMask', '')!r}", f"LHM={v.get('LeftHandMask', '')!r}", f"ranged={v.get('rangedWeapon')}",
                     f"idle {top_tracks(s)}"]
        g = gaits.get(tag, {})
        for gait in ("walk", "run", "sprint"):
            if gait in g:
                line.append(f"{gait} {top_tracks(g[gait], 2)} {g[gait]['an']}")
        line.append(f"blend_to_u{blend_updates(rows, tag)}")
        for f in ("SE", "NW"):
            try:
                body, extra, box = picture_row(shots, tag, f, bases[f])
                line.append(f"{f}: body {body} extra {extra} box {box}")
            except Exception:
                pass
        print("  ".join(line))
    for e in errors:
        print("PROBLEM", e)
    if args.sheet and shots.exists():
        from PIL import Image
        tiles = []
        for tag in infos:
            for f in ("SE", "NW"):
                p = shots / f"{tag}_{f}.png"
                if p.exists():
                    tiles.append(Image.open(p).convert("RGB").crop(CROP).resize((240, 240), Image.NEAREST))
        cols = 8
        sheet = Image.new("RGB", (240 * cols, 240 * ((len(tiles) + cols - 1) // cols)))
        for i, t in enumerate(tiles):
            sheet.paste(t, ((i % cols) * 240, (i // cols) * 240))
        sheet.save(args.sheet)
    return 0


if __name__ == "__main__":
    sys.exit(main())
