#!/usr/bin/env python3
"""Checks our engine's first fills against the loot model (spec/sim/loot-decay.md, part 1): the pair records our live-game test writes
(crates/apps/client/tests/loot_fill.rs, same record shape as the stock sampler `lo8_sampler.lua`) go through the same 5 sigma check as the stock's
(tests/oracle/sim/check_loot.py). Prints the same summary line and one line per differing pair; exit code 0 when at least MIN_AGREE_SHARE agree.
  python3 tests/oracle/loot/check_ours.py PAIRS.jsonl [--verbose]"""
import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "sim"))
import check_loot as C  # noqa: E402
import model_loot as M  # noqa: E402

# The stock agrees in 292 of 294 pairs (two outliers of the first, 1,000-fill run: loot-decay.md "Numbers").
MIN_AGREE_SHARE = 0.99


def check_bags(path, tab):
    """Bag contents (loot-decay.md L18): the list of the bag's own kind rolled twice, junk first, per call; the stock's rule of
    check_items_wave.check_bags: a bag whose expected contents reach 40 percent of its capacity is left out (a full bag stops filling), as is an
    item expected fewer than 8 times over all bags."""
    SIGMA = 5.0
    opts = dict(M.DEFAULT_LOOT_OPTIONS)
    bags = items = bad = 0
    for line in open(path):
        r = json.loads(line)
        top = tab.tops.get(r["bag"])
        if r.get("kind") != "bag" or not isinstance(top, dict):
            continue
        parts = []
        if top.get("junk") and top["junk"].get("items"):
            parts.append(M.call_stats(tab, top["junk"], True, opts))
        parts.append(M.call_stats(tab, top, False, opts))
        comb = M.combine(parts)
        if sum(v[2] for v in comb.values()) * 2 > 0.4 * (r["cap"] or 15):
            continue
        comb = {k: v for k, v in comb.items() if k not in ("Base.CarKey", "Base.KeyRing")}
        bags += 1
        for item, (m, v, _) in comb.items():
            mu, var = 2 * m * r["bags"], 2 * v * r["bags"]
            if mu < 8:
                continue
            items += 1
            if abs(r["tally"].get(item, 0) - mu) > SIGMA * math.sqrt(max(var, 1e-9)) + 1:
                bad += 1
                print(f"DIFF bag {r['bag']} {item}: {r['tally'].get(item, 0)} model {mu:.1f}")
    print(f"bag contents (ours): bags kinds {bags}, items compared {items}, differing {bad}")
    return 0 if bags and bad <= max(1, items // 200) else 1


def check_variants(folder, tab):
    """Option variants (loot-decay.md L9 to L13): our pairs per variant through the same model options as the stock's
    (check_loot.variant_opts); the item-kind table is the stock's own run of probe lo10 phase 1."""
    runs = sorted((M.ROOT / ".local/golden/sim/loot_opt").glob("2026*"))
    tab.load_typemap(runs[-1] / "out.jsonl")
    total = bad_pairs = 0
    for variant, (agree, pairs, details) in C.check_variants(folder, tab).items():
        total += pairs
        bad_pairs += pairs - agree
        print(f"variant {variant}: {agree} of {pairs} pairs agree" + (f" {details[:1]}" if details else ""))
    return 0 if total and bad_pairs <= 2 else 1


def main(argv):
    paths = [a for a in argv if not a.startswith("--")]
    tab = M.Tables()
    if "--variants" in argv:
        return check_variants(paths[0], tab)
    if "--bags" in argv:
        return check_bags(paths[0], tab)
    pairs = agree = compared = extras = 0
    for line in open(paths[0]):
        d = json.loads(line)
        if d.get("kind") != "pair":
            continue
        r = C.check_pair(tab, d)
        pairs += 1
        compared += r["compared"]
        agree += not r["bad"]
        extras += len(r["extras"])
        if r["bad"]:
            print(f"DIFF {d['room']}/{d['cont']}: {r['bad'][:4]}")
    print(f"first fills (ours): pairs {pairs}, agree {agree}, items compared {compared}, unexpected items {extras}")
    return 0 if pairs and agree >= MIN_AGREE_SHARE * pairs else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
