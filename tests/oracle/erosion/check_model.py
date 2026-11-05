#!/usr/bin/env python3
"""Compares the reference erosion model (erosion_model.py, built from spec/data/erosion*.tsv) with version 2 oracle dumps.

    python3 tests/oracle/erosion/check_model.py DUMP_NAME [DUMP_NAME ...] [--show N]

For every level 0 square of every chunk of a dump, in the dump's load order: the model gets the object list before erosion, the
exterior flag, the square's noise value, soil class and draw number and the header's season and clock, and must give the same
records and the same object list (and attached pictures) as the game. Squares with content the engine spec does not cover (walls,
streets, flower beds, ferns and other generic plants) are counted as out of scope. Research tool (spec writer); not engine code.
"""
import collections
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import erosion_model as em  # noqa: E402
import noise_model as nm  # noqa: E402

OUT_OF_SCOPE_PREFIX = ("f_flowerbed_1", "vegetation_ornamental_01", "d_generic_1_", "blends_street")


def attached_equal(sprites, want_att, got_att):
    """Attached pictures compared on the objects erosion made or renamed (the others carry map blends the model does not track)."""
    parts = sprites.split("|")
    want, got = want_att.split("|"), got_att.split("|")
    if len(want) != len(parts) or len(got) != len(parts):
        return False
    return all(want[i] == got[i] for i, p in enumerate(parts) if "~" in p)


def wall_sprites():
    """Names of the sprites whose tile definition gives them the object type wall (spec/data/tile-definitions.md P2)."""
    sys.path.insert(0, str(nm.ROOT / "tools" / "oracle"))
    import pztiles
    out = set()
    for p in sorted((nm.ROOT / ".local/oracle-install/media/tile_definitions").glob("*.tiles")):
        _, sets = pztiles.read_binary(p)
        for ts in sets:
            for i, t in enumerate(ts["tiles"]):
                if any(k.strip() == "wall" for k, _ in t):
                    out.add(f"{ts['name']}_{i}")
    return out


def main(names, show):
    table = em.load_draw_table()
    walls = wall_sprites()
    shown = 0
    for name in names:
        stats = collections.Counter()
        cycle = em.PlantCycle()
        state = None
        for line in open(nm.ROOT / ".local/golden/erosion" / f"{name}.jsonl"):
            d = json.loads(line)
            if d["kind"] == "header":
                state = {"season": d["season"], "day": d["seasonDay"], "days": d["seasonDays"], "etick": d["etick"]}
            if d["kind"] != "chunk":
                continue
            for s in d["sq"]:
                x, y, e, _, soil, mg, do_nothing, _, regs, sprites, ext, att, pre, pre_ext = s[:14]
                pre_names = pre.split("|")
                floor_ok = bool(pre_names) and pre_names[0].startswith("blends_natural_01")
                if not floor_ok or any(n.startswith(OUT_OF_SCOPE_PREFIX) for n in pre_names) or "~" in pre:
                    stats["out of scope"] += 1
                    continue
                r = table[(abs(x) % 90) + (abs(y) % 90) * 90]
                got_regs = regs
                got_sprites = sprites
                got_att = att
                res = em.process_square(pre_names, pre_ext == 1, e, soil, r, state, cycle, any(n in walls for n in pre_names))
                if res is None:
                    want_regs, want_sprites, want_att = "", pre, "|".join("" for _ in pre_names)
                else:
                    recs, texts, atts = res
                    want_regs = "/".join(em.record_text(q) for q in recs)
                    want_sprites = "|".join(texts)
                    want_att = "|".join(atts)
                ok_regs = want_regs == got_regs
                ok_spr = want_sprites == got_sprites
                ok_att = attached_equal(got_sprites, want_att, got_att)
                stats["squares"] += 1
                stats["records equal" if ok_regs else "RECORDS DIFFER"] += 1
                stats["objects equal" if ok_spr else "OBJECTS DIFFER"] += 1
                stats["attached equal" if ok_att else "ATTACHED DIFFER"] += 1
                if not (ok_regs and ok_spr and ok_att) and shown < show:
                    shown += 1
                    print("  DIFF", x, y, "e", e, "soil", soil, "r", r, "ext", pre_ext)
                    print("    pre :", pre)
                    print("    want:", want_regs, "##", want_sprites, "##", want_att)
                    print("    got :", got_regs, "##", got_sprites, "##", got_att)
        print(name, dict(sorted(stats.items())))


if __name__ == "__main__":
    args = sys.argv[1:]
    show = 0
    if "--show" in args:
        i = args.index("--show")
        show = int(args[i + 1])
        del args[i:i + 2]
    main(args, show)
