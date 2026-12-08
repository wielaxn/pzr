#!/usr/bin/env python3
"""DANGER-PROBE-1 report, part II: the live landings of d1_live.lua (rows `land`, `miss`, `noattack`, `mser`) against the same model as d1_report.py.

    python3 tests/oracle/danger/d1_live_report.py [RUN_DIR_OR_JSONL] [--part dirs|sides|pain|loss|multi|sleep|all]
"""
import argparse, json, math, sys
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import d1_report as R  # noqa: E402

ROOT = R.ROOT
KIND = {"b": "bite", "c": "laceration", "s": "scratch", "d": "deep"}


def load(path):
    p = Path(path)
    if p.is_dir():
        p = p / "mod_output.jsonl"
    return [json.loads(l) for l in p.read_text().splitlines() if l.strip()]


def landings(rows, tag_prefix=None):
    return [r for r in rows if r.get("ev") == "land" and (tag_prefix is None or r["tag"].startswith(tag_prefix))]


def dirs(rows):
    print("== eight directions (the player faces +x; angle = zombie direction in degrees, + toward +y): the side test, the reaction text, the part, the kind")
    by = defaultdict(list)
    for r in landings(rows, "dirs"):
        by[r["deg"]].append(r)
    for deg in sorted(by):
        v = by[deg]
        print(f"deg {deg:3d}: landings {len(v):3d}  side {dict(Counter(r['side'] for r in v))}  reaction {dict(Counter(r['react0'] for r in v))}  var {dict(Counter(r['var0'] for r in v))}"
              f"  rel-angle {sorted(set(round(r['angle']) for r in v))}")
    n_all = [r for r in rows if r.get("ev") in ("miss",) and r.get("tag") == "dirs"]
    print(f"misses (attack ended with no wound): {len(n_all)}; no attack: {len([r for r in rows if r.get('ev') == 'noattack' and r.get('tag') == 'dirs'])}")


def sides(rows):
    print("== the four sides, one zombie 0.7 tiles away, hands empty, naked, no weapon: live landings against the model")
    SIDE = {"side_front": "FRONT", "side_behind": "BEHIND", "side_left": "LEFT", "side_right": "RIGHT"}
    for tag, side in SIDE.items():
        land = landings(rows, tag)
        miss = [r for r in rows if r.get("ev") == "miss" and r.get("tag") == tag]
        noatt = [r for r in rows if r.get("ev") == "noattack" and r.get("tag") == tag]
        if not land and not miss:
            continue
        attacks = len(land) + len(miss)
        A, B, C = R.thresholds(-5, side)
        mod = R.kind_model(A, B, C)
        kc = Counter(r["wk"][:1] if r["wk"] else "?" for r in land)
        pc = Counter(r["partidx"] for r in land)
        N = len(land)
        print(f"{tag:12s} attacks {attacks} (landed {N}, no wound {len(miss)} = {len(miss) / max(1, attacks):.3f}, model {mod['n']:.3f}; no attack {len(noatt)})  side text {dict(Counter(r['side'] for r in land))}")
        z = lambda k, n, p: R.z_of(k, n, p) if 0 < p < 1 else 0.0
        print(f"    z of the no-wound count {z(len(miss), attacks, mod['n']):.2f}; kinds among wounds: " +
              "  ".join(f"{KIND[k]} {kc.get(k, 0) / N:.3f}({mod[k] / (1 - mod['n']):.3f})" for k in 'scb') + f"  chi2 {R.chi2(kc, {k: N * mod[k] / (1 - mod['n']) for k in 'scb'})}")
        m = R.part_model(side)
        parts = "  ".join(f"{R.PARTS[i][:6]}={pc.get(i, 0) / N:.3f}({m[i]:.3f})" for i in range(11))
        s, df = R.chi2(pc, {i: N * m[i] for i in range(11)})
        print(f"    parts {parts}  legs {sum(v for k, v in pc.items() if k > 10)}  chi2 {s:.1f}/{df} p={R.chi2_sf(s, df):.3f}")


def loss(rows):
    print("== immediate loss of the wounded part at the landing update (health below 100 at the landing)")
    v = [100 - r["health"] for r in landings(rows)]
    if v:
        mean = sum(v) / len(v)
        sd = math.sqrt(sum((x - mean) ** 2 for x in v) / max(1, len(v) - 1))
        print(f"n {len(v)} mean {mean:.3f} (model 7.25, se {sd / math.sqrt(len(v)):.3f}) sd {sd:.3f} (model 4.50) max {max(v):.2f}")
    # the share identity: the body's overall health fell by the part's share of the loss
    by = defaultdict(list)
    for r in landings(rows):
        loss = 100 - r["health"]
        if loss > 1.0:
            by[r["part"]].append((100 - r["overall0"]) / loss)
    print("body fall per point of part loss (= the part's share / 100 when the identity holds; first landing on a clean part): " +
          "  ".join(f"{k}:{sum(x) / len(x):.3f}(n {len(x)})" for k, x in sorted(by.items())))


def pain(rows):
    print("== Pain statistic at the landing update (p0), 1, 2, 5, 10 updates later, by kind and part; PW = p0 / burst")
    agg = defaultdict(list)
    for r in landings(rows):
        agg[(r["wk"][:1], r["part"])].append(r)
    BURST = {"b": 25, "c": 18, "s": 18}
    print(f"{'kind':5s}{'part':12s}{'n':>4s} {'p0':>8s} {'p1':>8s} {'p2':>8s} {'p5':>8s} {'p10':>8s}   p0/burst")
    for key in sorted(agg):
        v = agg[key]
        mean = lambda f: sum(x[f] for x in v) / len(v)
        print(f"{key[0]:5s}{key[1]:12s}{len(v):4d} {mean('pain0'):8.3f} {mean('pain1'):8.3f} {mean('pain2'):8.3f} {mean('pain5'):8.3f} {mean('pain10'):8.3f}   {mean('pain0') / BURST.get(key[0], 18):.3f}")
    print("per landing: does the Pain at the landing update equal the burst (14/18/25 x weight)? Pain jumps between p0 and p1 beyond 0.2:", sum(1 for r in landings(rows) if abs(r['pain1'] - r['pain0']) > 0.2), "of", len(landings(rows)))


def multi(rows):
    print("== attackers: direct calls of the body-attack call with k real zombies behind the player in the attack state")
    for k in (1, 2, 3):
        ser = [r for r in rows if r.get("ev") == "mser" and r["tag"] == f"multi_k{k}"]
        if not ser:
            continue
        N = sum(r["N"] for r in ser)
        cnt = Counter()
        part = Counter()
        wounded = 0
        for r in ser:
            for kk, v in r["count"].items():
                cnt[kk] += v
            for item in r["raw"].split(";"):
                a, b = item.split(" ")[:2]
                if a[0] != "n":
                    part[int(a[1:])] += 1
                    wounded += 1
        n = max(r["attackers"] for r in ser)
        A, B, C = R.thresholds(-5, "BEHIND", n)
        mod = R.kind_model(A, B, C)
        print(f"k={k}: windows {len(ser)} attackers read {sorted(set(r['attackers'] for r in ser))} side {sorted(set(r['side'] for r in ser))} calls {N}  thresholds {(A, B, C)}  counts {dict(cnt)}  model " +
              "  ".join(f"{x}:{N * mod[x]:.0f}" for x in 'nscb') + "  max|z| " + f"{max([abs(R.z_of(cnt.get(x, 0), N, mod[x])) for x in 'nscb' if 0 < mod[x] < 1] or [0]):.2f}")
        neck = part.get(9, 0) / max(1, wounded)
        print(f"      neck share among wounded {neck:.4f} (model: one attacker behind 0.2131; spec rule 10 n + 5 percent forced then 91 percent kept)  head {part.get(8, 0) / max(1, wounded):.4f} groin {part.get(10, 0) / max(1, wounded):.4f}")
        print("      parts " + " ".join(f"{R.PARTS[i][:6]}={part.get(i, 0) / max(1, wounded):.4f}" for i in range(11)))


def sleep(rows):
    print("== sleeping player")
    for r in rows:
        if r.get("ev") in ("noattack",) and r.get("tag", "").startswith("sleep"):
            pass
    print("no attack seen in", len([r for r in rows if r.get("ev") == "noattack" and r.get("tag", "").startswith("sleep")]), "trials; landings", len(landings(rows, "sleep")))
    for r in landings(rows, "sleep"):
        print(r["tag"], "asleep before/after", r["asleep0"], r["asleep1"], r["asleep10"], "react", r["react0"])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run", nargs="?", default=str(ROOT / ".local/golden/danger_probes/d1_live"))
    ap.add_argument("--part", default="all")
    a = ap.parse_args()
    rows = load(a.run)
    for name, fn in (("dirs", dirs), ("sides", sides), ("loss", loss), ("pain", pain), ("multi", multi), ("sleep", sleep)):
        if a.part in ("all", name):
            fn(rows)
            print()


if __name__ == "__main__":
    main()
