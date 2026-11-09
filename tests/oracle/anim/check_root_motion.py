#!/usr/bin/env python3
"""Root-motion travel of the walking clips against the measured player speeds (spec/render/animation-clips.md, rule AC-R3).

    python3 tests/oracle/anim/check_root_motion.py

For a clip, the travel is the horizontal distance of the track of the bone `Translation_Data` between its first and last key
(clip units, the deferred axis rule of the spec: forward distance is the bone's -z, `y` axis mode). The game moves a character by
that travel times the motion scale of media/AnimSets/Defaults.xml (1.6) times the playing speed of the track, per clip loop.
The measured player speeds (spec/sim/client-rates.md G2: walk 1.4609 + 0.8985 v, run 2.3576 + 2.8585 v, sprint 3.2858 + 3.0487 v tiles per
second at the walk or run variable v) are printed next to the prediction.
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools" / "oracle"))
import pzmodel_read as r  # noqa: E402


def travel(media, rel):
    for ext in (".x", ".X"):
        p = media / "anims_X" / (rel + ext)
        if p.exists():
            break
    else:
        raise FileNotFoundError(rel)
    d = r.read_x(p, keep_keys_of=("Translation_Data",))
    s = d["animation_sets"][0]
    dur = s["last_tick"] / d["ticks_per_second"]
    for t in s["tracks"]:
        if t["bone"] == "Translation_Data":
            pos = t["keys"][2]["data"]
            return dur, -pos[-1][1][2] + pos[0][1][2]
    return dur, 0.0


def scale(media):
    text = (media / "AnimSets" / "Defaults.xml").read_text()
    return float(re.search(r"<MotionScale>([^<]+)", text).group(1))


def resolved_node_speed(media, rel):
    """m_SpeedScale of an animation node file, following x_extends up the chain (child first)."""
    path = media / "AnimSets" / rel
    seen = 0
    while path.exists() and seen < 8:
        text = path.read_text(errors="replace")
        m = re.search(r"<m_SpeedScale>([^<]+)", text)
        if m:
            return float(m.group(1))
        ext = re.search(r'x_extends="([^"]+)"', text)
        if not ext:
            return 1.0
        path = (path.parent / ext.group(1)).resolve()
        seen += 1
    return 1.0


# zombie walk types: measured tiles per second of spec/sim/client-rates.md Z1 (median of steps, 4 stretches of 3 or 4 zombies)
ZOMBIE_ROWS = [("walk type 1", "Zombie/Zombie_Walk", "zombie/walktoward/walktoward1.xml", 1.217),
               ("walk type 3", "Zombie/Zombie_Walk3", "zombie/walktoward/walktoward3.xml", 1.269),
               ("walk type 4", "Zombie/Zombie_Walk4", "zombie/walktoward/walktoward4.xml", 1.428),
               ("walk type 5", "Zombie/Zombie_Walk3", "zombie/walktoward/walktoward5.xml", 1.459),
               ("sprint1", "Zombie/Zombie_Sprint", "zombie/walktoward/sprint1.xml", 3.629),
               ("slow1", "Zombie/Zombie_Walk5", "zombie/walktoward/zombieWalkSlow1.xml", 0.469),
               ("slow2", "Zombie/Zombie_Walk2", "zombie/walktoward/zombieWalkSlow2.xml", 0.639),
               ("slow3", "Zombie/Zombie_Walk5", "zombie/walktoward/zombieWalkSlow3.xml", 0.425)]


def main():
    media = r.install_media()
    ms = scale(media)
    print(f"motion scale {ms}")
    rows = [("Bob/Bob_WalkSlow", 1.04, 0.0, "walk line at v = 0", lambda v: 1.4609 + 0.8985 * v),
            ("Bob/Bob_Walk", 1.04, 1.0, "walk line at v = 1", lambda v: 1.4609 + 0.8985 * v),
            ("Bob/Bob_Run", 1.04, 1.0, "run line at v = 1", lambda v: 2.3576 + 2.8585 * v),
            ("Bob/Bob_Sprint", 0.96, 1.0, "sprint line at v = 1", lambda v: 3.2858 + 3.0487 * v)]
    bad = 0
    for rel, node_speed, v, label, line in rows:
        dur, tr = travel(media, rel)
        pred = tr * ms / dur * node_speed
        meas = line(v)
        err = pred / meas - 1
        print(f"{rel:18s} duration {dur:.4f} s travel {tr:.4f}  predicted {pred:.3f} tiles/s  measured ({label}) {meas:.3f}  error {err * 100:+.2f} %")
        bad += abs(err) > 0.02
    for label, clip, node, meas in ZOMBIE_ROWS:
        dur, tr = travel(media, clip)
        sp = resolved_node_speed(media, node)
        pred = tr * ms / dur * sp
        err = pred / meas - 1
        print(f"zombie {label:12s} {clip:22s} duration {dur:.4f} travel {tr:.4f} node speed {sp:.2f}  predicted {pred:.3f}  measured {meas:.3f}  error {err * 100:+.2f} %")
        bad += abs(err) > 0.02
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
