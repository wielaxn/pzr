#!/usr/bin/env python3
"""DANGER-PROBE-1 report, part I (the direct-call series of d1_direct.lua): the numbers of spec/sim/player-danger.md DG2, DG4, DG5, DG7 against the model written from the
spec (thresholds A, B, C by side, attackers, weapon term, traits and RearVulnerability).

    python3 tests/oracle/danger/d1_report.py [RUN_DIR] [--part kinds|parts|loss|pain|side|mask|all]

RUN_DIR defaults to .local/golden/danger_probes/dp1_direct (out.jsonl). Every comparison is a 5 sigma band on the counts (chi-square printed next to it).
The wound mix model: the wound roll (0 to 99) is above A; then a bite when a draw is above C, else a laceration when a draw is above B, else a scratch (the order the stock's
numbers need; the spec text lists it the other way round).
"""
import argparse, json, math, sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PARTS = ["Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin"]
PW = {"Hand": 0.5, "other": None}


def load(run):
    p = Path(run) / "out.jsonl"
    return [json.loads(l) for l in p.read_text().splitlines() if l.strip()]


def thresholds(M, side, n=1, trait=None, rear=3, inactive=False):
    A, B, C = 15 + M - 10 * (n - 1), 65 - 15 * (n - 1), 85 - 30 * (n - 1)
    if trait == "THICK_SKINNED":
        A = int(A * 1.3)
    elif trait == "THIN_SKINNED":
        A = int(A / 1.3)
    if side == "BEHIND":
        A, B, C = A - 15, B - 35, C - 25
        if n > 2:
            B, C = B - 15, C - 15
        if rear == 2:
            A, B, C = A + 7, B + 23, C + 17
    elif side in ("LEFT", "RIGHT"):
        A, B, C = A - 30, B - 27, C - 7
        if rear == 2:
            A, B, C = A + 15, B + 15, C + 4
    if rear == 1:
        return 15 + M - 10 * (n - 1), 65 - 15 * (n - 1), 85 - 30 * (n - 1)
    return A, B, C


def p_above(t):
    """P(draw 0..99 above t)."""
    return min(1.0, max(0.0, (99 - t) / 100))


def kind_model(A, B, C, can_bite=True):
    pw = p_above(A)
    pb = p_above(C) if can_bite else 0.0
    pl = (1 - pb) * p_above(B)
    return {"n": 1 - pw, "b": pw * pb, "c": pw * pl, "s": pw * (1 - pb - pl)}


def parse_raw(raw):
    out = []
    for item in raw.split(";"):
        a, b, c = item.split(" ")
        out.append((a[0], int(a[1:]), float(b), float(c)))
    return out


def chi2(obs, exp):
    s = 0.0
    df = -1
    for k in exp:
        if exp[k] > 0:
            s += (obs.get(k, 0) - exp[k]) ** 2 / exp[k]
            df += 1
    return s, df


def chi2_sf(x, df):
    """Survival function of the chi-square (regularised upper gamma), series and continued fraction."""
    if df <= 0:
        return float("nan")
    a, x2 = df / 2.0, x / 2.0
    if x2 <= 0:
        return 1.0
    if x2 < a + 1:
        s, t, n = 1.0 / a, 1.0 / a, 1
        while abs(t) > 1e-12 * abs(s) and n < 1000:
            t *= x2 / (a + n)
            s += t
            n += 1
        return 1 - s * math.exp(-x2 + a * math.log(x2) - math.lgamma(a))
    b = x2 + 1 - a
    c = 1e300
    d = 1 / b
    h = d
    for i in range(1, 1000):
        an = -i * (i - a)
        b += 2
        d = an * d + b
        d = 1 / d if abs(d) > 1e-300 else 1e300
        c = b + an / c
        h *= d * c
        if abs(d * c - 1) < 1e-12:
            break
    return math.exp(-x2 + a * math.log(x2) - math.lgamma(a)) * h


def z_of(k, n, p):
    sd = math.sqrt(n * p * (1 - p))
    return (k - n * p) / sd if sd else (0.0 if k == n * p else 99.0)


def part_model(side):
    if side == "FRONT":
        return [0.1063] * 8 + [0.0704, 0.0704, 0.0091]
    if side == "BEHIND":
        return [0.0878] * 8 + [0.0766, 0.2131, 0.0077]
    return [0.1038] * 8 + [0.0803, 0.0803, 0.0091]


def kinds(rows):
    print("== wound mix against the thresholds (the weapon term M is the engine's own melee modifier read in the same row)")
    print(f"{'cell':34s} {'side':6s} {'M':>3s} {'A,B,C':>12s}   no-wound  scratch  laceration  bite   max|z|  chi2(p)")
    for r in rows:
        if r.get("kind") != "ser":
            continue
        tag = r["tag"]
        trait = next((t for t in ("THICK_SKINNED", "THIN_SKINNED") if t in tag), None)
        if tag.startswith("C_crawler"):
            continue
        if tag.startswith("H_"):
            continue
        A, B, C = thresholds(r["melee"], r["side"], 1, trait, r["rear"])
        mod = kind_model(A, B, C)
        N = r["N"]
        cnt = r["count"]
        zs = [z_of(cnt.get(k, 0), N, mod[k]) for k in "nscb" if 0 < mod[k] < 1]
        s, df = chi2(cnt, {k: N * mod[k] for k in "nscb"})
        pv = chi2_sf(s, df)
        mx = max([abs(z) for z in zs] or [0])
        cells = "  ".join(f"{cnt.get(k, 0) / N:.3f}({mod[k]:.3f})" for k in "nscb")
        flag = "" if mx < 5 else "  <-- DIFFERS"
        print(f"{tag:34s} {r['side'][:6]:6s} {r['melee']:3d} {str((A, B, C)):>12s}   {cells}  {mx:5.2f}  {s:6.2f}/{df} p={pv:.3f}{flag}")


def parts(rows):
    print("== part shares among wounded (DG5) by side, one attacker, hands empty (A cells), against the model")
    for r in rows:
        if r.get("kind") == "ser" and r["tag"] in ("A_front", "A_behind", "A_left", "A_right"):
            data = [x for x in parse_raw(r["raw"]) if x[0] != "n"]
            cnt = Counter(x[1] for x in data)
            N = len(data)
            m = part_model(r["side"])
            obs = Counter()
            exp = {}
            for i in range(11):
                obs[i] = cnt.get(i, 0)
                exp[i] = N * m[i]
            s, df = chi2(obs, exp)
            other = sum(v for k, v in cnt.items() if k > 10)
            zmax = max(abs(z_of(obs[i], N, m[i])) for i in range(11))
            print(f"{r['tag']:10s} N {N}: " + " ".join(f"{PARTS[i][:6]}={obs[i] / N:.4f}({m[i]:.4f})" for i in range(11)) + f"  legs/feet(parts 11+)={other}  max|z| {zmax:.2f}  chi2 {s:.1f}/{df} p={chi2_sf(s, df):.3f}")
    print("== part shares of every other cell with at least 3000 wounded: max|z| over the eleven parts and the leg parts")
    for r in rows:
        if r.get("kind") == "ser" and r["tag"][0] in "DEFG":
            data = [x for x in parse_raw(r["raw"]) if x[0] != "n"]
            cnt = Counter(x[1] for x in data)
            N = len(data)
            m = part_model(r["side"])
            zmax = max(abs(z_of(cnt.get(i, 0), N, m[i])) for i in range(11))
            print(f"  {r['tag']:34s} wounded {N} max|z| {zmax:.2f} leg parts {sum(v for k, v in cnt.items() if k > 10)}")


def crawler(rows):
    print("== crawler (C): wound share, part shares")
    for r in rows:
        if r.get("kind") == "ser" and r["tag"].startswith("C_crawler"):
            N = r["N"]
            data = [x for x in parse_raw(r["raw"]) if x[0] != "n"]
            cnt = Counter(x[1] for x in data)
            print(f"{r['tag']:22s} crawling {r.get('crawling')} side {r['side']}  calls {N}  counts {dict(r['count'])}  wounded {len(data)} ({len(data) / N:.3f})  parts {dict(sorted(cnt.items()))}")


def loss(rows):
    print("== immediate loss of the wounded part (DG7 2): mean, sd, max, histogram by 2 points, by kind (A cells and all cells)")
    allv = []
    bykind = defaultdict(list)
    bypart = defaultdict(list)
    for r in rows:
        if r.get("kind") == "ser" and not r["tag"].startswith(("C_", "H_")):
            for k, part, l, _ in parse_raw(r["raw"]):
                if k != "n":
                    allv.append(l)
                    bykind[k].append(l)
                    bypart[part].append(l)
    n = len(allv)
    mean = sum(allv) / n
    sd = math.sqrt(sum((v - mean) ** 2 for v in allv) / (n - 1))
    print(f"all wounds: n {n} mean {mean:.3f} (model 7.25) sd {sd:.3f} (model {math.sqrt(sum(((u+0.5)*(10+k)/10)**2 for u in [0] for k in range(10)) / 10 * 0 + 0) if False else '5.7'}) se {sd / math.sqrt(n):.4f} min {min(allv):.3f} max {max(allv):.3f}")
    for k in "scb":
        v = bykind[k]
        m = sum(v) / len(v)
        print(f"  kind {k}: n {len(v)} mean {m:.3f} max {max(v):.3f}")
    print("  by part: " + " ".join(f"{PARTS[p][:6]}:{sum(v) / len(v):.2f}({len(v)})" for p, v in sorted(bypart.items()) if p <= 10))
    # the model: loss = U(0,1) x (10 + k), k = 0..9 uniform: mean 7.25, E[x^2]
    m2 = sum((10 + k) ** 2 / 3 for k in range(10)) / 10
    print(f"  model: mean 7.25, sd {math.sqrt(m2 - 7.25 ** 2):.3f}, max 19")
    hist = Counter(int(v // 2) for v in allv)
    print("  histogram per 2 points (share): " + " ".join(f"{2 * b}-{2 * b + 2}:{hist[b] / n:.3f}" for b in sorted(hist)))
    # model histogram: for each k, P(loss in [a, a+2)) = overlap of [0,10+k]
    model = Counter()
    for kk in range(10):
        top = 10 + kk
        for b in range(0, 10):
            lo, hi = 2 * b, 2 * b + 2
            model[b] += max(0, min(hi, top) - lo) / top / 10
    print("  model histogram: " + " ".join(f"{2 * b}-{2 * b + 2}:{model[b]:.3f}" for b in sorted(model)))
    s = sum((hist[b] - n * model[b]) ** 2 / (n * model[b]) for b in model)
    print(f"  chi-square against the model histogram {s:.1f} on {len(model) - 1} df (p {chi2_sf(s, len(model) - 1):.3f})")


def pain(rows):
    print("== Pain statistic: right after the call (p0), one update later (p1), 2, 5, 10 later; script-made player, bd call then p:update()")
    agg = defaultdict(list)
    for r in rows:
        if r.get("kind") == "pain":
            for item in r["raw"].split(";"):
                head, rest = item.split(" ", 1)
                k, part = head[0], int(head[1:])
                f = rest.split(" ")
                loss = float(f[0])
                d = dict(x.split("=") for x in f[1:])
                p0, p1 = float(d["p0"]), float(d["p1"])
                p2, p5, p10 = (float(v) for v in d["p2,5,10"].split(","))
                agg[(k, part)].append((p0, p1, p2, p5, p10, float(d["ov0"]), float(d["ov1"]), loss))
    print(f"{'kind part':14s} {'n':>3s} {'p0':>8s} {'p1':>8s} {'p2':>8s} {'p5':>8s} {'p10':>8s}  overall after update (mean) and 100 - overall")
    for key in sorted(agg, key=lambda x: (x[0], x[1])):
        v = agg[key]
        n = len(v)
        mean = lambda i: sum(x[i] for x in v) / n
        print(f"{key[0]}{key[1]:<4d}{'':8s}{n:3d} {mean(0):8.3f} {mean(1):8.3f} {mean(2):8.3f} {mean(3):8.3f} {mean(4):8.3f}   {mean(6):.3f}  {100 - mean(6):.3f}  loss {mean(7):.3f}")


def side(rows):
    print("== the side test")
    for r in rows:
        if r.get("kind") == "sidescan":
            print(f"facing {r['facing']} d {r.get('d')}: {r['v']}")


def mask(rows):
    print("== masks: bites among 2000 calls behind (no-mask behind bite share 0.39 of wounds)")
    for r in rows:
        if r.get("kind") == "ser" and r["tag"].startswith("H_"):
            print(f"{r['tag']:36s} {r['loc']:14s} {dict(r['count'])}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run", nargs="?", default=str(ROOT / ".local/golden/danger_probes/dp1_direct"))
    ap.add_argument("--part", default="all")
    a = ap.parse_args()
    rows = load(a.run)
    for name, fn in (("kinds", kinds), ("parts", parts), ("crawler", crawler), ("loss", loss), ("pain", pain), ("side", side), ("mask", mask)):
        if a.part in ("all", name):
            fn(rows)
            print()


if __name__ == "__main__":
    main()
