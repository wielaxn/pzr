#!/usr/bin/env python3
"""ZOMBIE-CROWD report: reads the runs of crowd_run.py (folders of .local/motion/ or the manifest) and prints the tables of spec/sim/zombie-crowd.md.

    python3 tests/oracle/zombie_crowd/crowd_report.py [RUN ...] [--part sep|att|keys|trip|hurt|dd|model|spread|all] [--ours]

RUN: run folders (.local/motion/zcrowd_*-<id>/ or .local/golden/zombie_crowd/...); none given: every run in .local/zcrowd/manifest.jsonl that is not a pilot.
Rates carry 95 percent intervals: means of per-trial numbers use Student's t over the trials (n small, so the t quantile, not 1.96); shares use Wilson; counts of rare events
use the exact Poisson (Garwood) interval. Between-session spread: every table that has several sessions gives the per-session means' standard deviation next to the
trial-to-trial one (the armour probe found sessions differing 2 to 5 times chance; the session is the unit of the interval where the table says "by session").
--ours adds the column of ours for the sep part, from .local/ui/ours_today/crowd/result.json (window_checks.py crowd, a run of 2026-11-17), with the same metrics.
"""
import argparse, json, math, statistics, sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
UPDATE_S = 1 / 60
T975 = {1: 12.706, 2: 4.303, 3: 3.182, 4: 2.776, 5: 2.571, 6: 2.447, 7: 2.365, 8: 2.306, 9: 2.262, 10: 2.228, 11: 2.201, 12: 2.179, 13: 2.160, 14: 2.145, 15: 2.131,
        16: 2.120, 17: 2.110, 18: 2.101, 19: 2.093, 20: 2.086, 25: 2.060, 30: 2.042, 40: 2.021, 60: 2.000, 120: 1.980}


def tcrit(df):
    if df < 1:
        return float("nan")
    keys = sorted(T975)
    for k in keys:
        if df <= k:
            return T975[k]
    return 1.96


def mean_ci(xs):
    """(mean, half width of the 95 percent t interval, n)."""
    xs = [x for x in xs if x is not None]
    if not xs:
        return (float("nan"), float("nan"), 0)
    m = statistics.fmean(xs)
    if len(xs) < 2:
        return (m, float("nan"), len(xs))
    return (m, tcrit(len(xs) - 1) * statistics.stdev(xs) / math.sqrt(len(xs)), len(xs))


def fmt(ci, digits=2):
    m, h, n = ci
    if n == 0:
        return "-"
    return f"{m:.{digits}f} +-{h:.{digits}f} (n {n})" if h == h else f"{m:.{digits}f} (n {n})"


def wilson(k, n, z=1.96):
    if n == 0:
        return (float("nan"), float("nan"))
    p = k / n
    d = 1 + z * z / n
    c = p + z * z / (2 * n)
    r = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n))
    return ((c - r) / d, (c + r) / d)


def poisson_cdf(k, mu):
    return sum(math.exp(-mu) * mu ** i / math.factorial(i) for i in range(k + 1)) if mu < 700 else 0.0


def poisson_ci(k, level=0.95):
    """Exact (Garwood) interval of a Poisson count k."""
    a = (1 - level) / 2
    lo = 0.0
    if k > 0:
        a_, b_ = 0.0, float(k)
        for _ in range(100):
            mid = (a_ + b_) / 2
            if 1 - poisson_cdf(k - 1, mid) < a:
                a_ = mid
            else:
                b_ = mid
        lo = (a_ + b_) / 2
    a_, b_ = float(k), float(k) + 10 * math.sqrt(k + 1) + 10
    for _ in range(100):
        mid = (a_ + b_) / 2
        if poisson_cdf(k, mid) > a:
            a_ = mid
        else:
            b_ = mid
    return lo, (a_ + b_) / 2


def load_run(path):
    path = Path(path)
    f = path / "mod_output.jsonl" if path.is_dir() else path
    rows = []
    for line in f.read_text().splitlines():
        if line.strip():
            try:
                rows.append(json.loads(line))
            except ValueError:
                pass
    return rows


def run_paths(args):
    if args.runs:
        return [Path(r) for r in args.runs]
    man = ROOT / ".local" / "zcrowd" / "manifest.jsonl"
    out = []
    for line in man.read_text().splitlines() if man.exists() else []:
        r = json.loads(line)
        if r.get("run") and not r.get("pilot") and "pilot" not in r["name"]:
            out.append(Path(r["run"]))
    return out


class Run:
    def __init__(self, path):
        self.path = Path(path)
        self.name = self.path.name
        self.rows = load_run(path)
        self.ev = defaultdict(list)
        for r in self.rows:
            if "ev" in r:
                self.ev[r.get("ev")].append(r)
        self.by_tag = defaultdict(lambda: defaultdict(list))
        for r in self.rows:
            if "ev" in r and r.get("tag"):
                self.by_tag[r["tag"]][r["ev"]].append(r)
        self.session = self.name.split("-")[-1]

    def tags(self, prefix):
        return sorted(t for t in self.by_tag if t.startswith(prefix))


def parse_sample(r):
    zs = []
    for part in r["z"].split(";") if r.get("z") else []:
        i, x, y, st = part.split(":", 3)
        zs.append((int(i), float(x), float(y), st))
    return zs


def pairs(zs):
    out = []
    for a in range(len(zs)):
        for b in range(a + 1, len(zs)):
            out.append(math.hypot(zs[a][1] - zs[b][1], zs[a][2] - zs[b][2]))
    return out


SEP_TIMES = (2, 5, 9, 14, 20)


def sep_metrics(samples):
    """Per trial: for each sample time in seconds, the pairs within 0.3 and 0.6, the nearest pair, the nearest to the player, the player's move, the share in contact and the attackers."""
    out = {}
    by_t = {s["t"]: s for s in samples}
    for sec in SEP_TIMES:
        t = min(by_t, key=lambda x: abs(x - sec * 60), default=None)
        if t is None or abs(t - sec * 60) > 6:
            continue
        s = by_t[t]
        zs = parse_sample(s)
        pr = pairs(zs)
        dp = sorted(math.hypot(z[1] - s["px"], z[2] - s["py"]) for z in zs)
        out[sec] = {"p03": sum(d < 0.3 for d in pr), "p06": sum(d < 0.6 for d in pr), "min_pair": min(pr) if pr else None, "nearest_player": dp[0] if dp else None,
                    "moved": math.hypot(s["px"], s["py"]), "att": s["att"], "n": len(zs), "median_d": statistics.median(dp) if dp else None,
                    "p90_d": dp[int(0.9 * (len(dp) - 1))] if dp else None, "within1": sum(d < 1.0 for d in dp)}
    return out


def part_sep(runs, ours):
    print("## sep: a crowd round a standing player (god mode, no keys), 25 s; sample times 2, 5, 9, 14, 20 s")
    cells = defaultdict(list)
    for run in runs:
        for tag in run.tags("sep_"):
            cell = tag.rsplit("_r", 1)[0]
            cells[cell].append((run.session, sep_metrics(run.by_tag[tag]["s"])))
    for cell in sorted(cells, key=lambda c: (c.split("_")[2], int(c.split("_")[1][1:]))):
        trials = cells[cell]
        sessions = sorted({s for s, _ in trials})
        print(f"\n{cell}: {len(trials)} trials in {len(sessions)} sessions")
        print("  sec | pairs <0.3 | pairs <0.6 | nearest pair | nearest to player | player moved | attackers | median d | 90% d")
        for sec in SEP_TIMES:
            g = lambda k: [m[sec][k] for _, m in trials if sec in m and m[sec][k] is not None]
            print(f"  {sec:3d} | {fmt(mean_ci(g('p03')), 1)} | {fmt(mean_ci(g('p06')), 1)} | {fmt(mean_ci(g('min_pair')), 3)} | {fmt(mean_ci(g('nearest_player')), 2)} | "
                  f"{fmt(mean_ci(g('moved')), 2)} | {fmt(mean_ci(g('att')), 1)} | {fmt(mean_ci(g('median_d')), 2)} | {fmt(mean_ci(g('p90_d')), 2)}")
        by_session = defaultdict(list)
        for s, m in trials:
            if 20 in m:
                by_session[s].append(m[20]["moved"])
        if len(by_session) > 1:
            means = [statistics.fmean(v) for v in by_session.values()]
            print(f"  player moved at 20 s by session (mean per session): {', '.join(f'{x:.2f}' for x in means)}  (sd between sessions {statistics.stdev(means):.2f}, inside {statistics.fmean([statistics.pstdev(v) for v in by_session.values() if len(v) > 1] or [float('nan')]):.2f})")
    for name, phases in (ours or {}).items():
        print(f"\nours ({name}; window_checks.py crowd, one run; the zombies 3 to 7 tiles out on the same spiral, the speeds in turn; same metrics):")
        print("  count | sec | pairs <0.3 | pairs <0.6 | nearest pair | nearest to player | player moved | median d | 90% d")
        for ph in phases:
            if not ph["active"] or not ph["count"]:
                continue
            for s in ph["separation"]:
                pts = s["points"]
                pl = s["player"]
                pr = [math.dist(pts[a], pts[b]) for a in range(len(pts)) for b in range(a + 1, len(pts))]
                dp = sorted(math.dist(p, pl) for p in pts)
                print(f"  {ph['count']:5d} | {s['at']:3d} | {sum(d < 0.3 for d in pr):4d} | {sum(d < 0.6 for d in pr):4d} | {min(pr):.3f} | {dp[0]:.2f} | {s['player_moved']:.2f} | "
                      f"{statistics.median(dp):.2f} | {dp[int(0.9 * (len(dp) - 1))]:.2f}")


def attack_runs(tagdata):
    """Per zombie: the update of each attack start and the length of each attack (updates), from the 'zt' rows."""
    starts, lengths = defaultdict(list), defaultdict(list)
    open_at = {}
    for r in tagdata.get("zt", []):
        z = r["z"]
        if r["to"] == "A":
            starts[z].append(r["t"])
            open_at[z] = r["t"]
        elif r["from"] == "A" and z in open_at:
            lengths[z].append(r["t"] - open_at.pop(z))
    return starts, lengths


def part_att(runs):
    print("## att: k shamblers evenly round the standing player at 2.5 tiles (god mode), 35 s; every state change logged")
    rows = defaultdict(list)
    for run in runs:
        for tag in run.tags("att_"):
            k = int(tag.split("_")[1][1:])
            td = run.by_tag[tag]
            starts, lengths = attack_runs(td)
            first = [s[0] for s in starts.values() if s]
            gaps = [b - a for s in starts.values() for a, b in zip(s, s[1:])]
            n_att = [len(starts.get(i, [])) for i in range(1, k + 1)]
            hit = sum(1 for r in td.get("pt", []) if "HitReaction" in r["sig"])
            stag = sum(1 for r in td.get("zt", []) if r["to"] == "S")
            rows[k].append({"session": run.session, "first": [f / 60 for f in first], "gaps": [g / 60 for g in gaps], "lengths": [l / 60 for ls in lengths.values() for l in ls],
                            "attacks_per_zombie": statistics.fmean(n_att) if n_att else 0, "stagger": stag, "hit_entries": hit, "n_att": n_att})
    print("  k | trials | first attack start s | attack starts per zombie in 35 s | gap between one zombie's attack starts s | attack length s | stagger-backs per zombie")
    for k in sorted(rows):
        tr = rows[k]
        first = [x for t in tr for x in t["first"]]
        gaps = [x for t in tr for x in t["gaps"]]
        lens = [x for t in tr for x in t["lengths"]]
        print(f"  {k} | {len(tr)} | {fmt(mean_ci(first), 2)} | {fmt(mean_ci([t['attacks_per_zombie'] for t in tr]), 2)} | {fmt(mean_ci(gaps), 2)} | {fmt(mean_ci(lens), 2)} | "
              f"{fmt(mean_ci([t['stagger'] / k for t in tr]), 2)}")


def part_keys(runs):
    print("## keys: the player's keys for 6 s from the first update it is in a bite's hit reaction (god mode; moved = distance from its place at the start of the keys)")
    cells = defaultdict(list)
    for run in runs:
        for tag in run.tags("keys_"):
            td = run.by_tag[tag]
            e = td.get("keys_end")
            if not e:
                continue
            e, st = e[0], td["keys_start"][0]
            t0 = st["t"]
            pt = [r for r in td.get("pt", []) if r["t"] >= t0]
            sigs = sorted({r["sig"] for r in pt})
            leave = next((r["t"] - t0 for r in pt if not r["sig"].startswith("HitReaction")), None)
            moving = next((r["t"] - t0 for r in pt if r["sig"].startswith(("Movement", "Aim", "SwipeStatePlayer"))), None)
            at = {}
            for s in td.get("s", []):
                for sec in (1, 3):
                    if abs((s["t"] - t0) - sec * 60) <= 3:
                        at[sec] = math.hypot(s["px"] - st["px"], s["py"] - st["py"])
            cells[(e["k"], e["variant"])].append({"moved": e["moved"], "sigs": sigs, "leave": leave, "moving": moving, "m1": at.get(1), "m3": at.get(3), "grabbed": st.get("grabbed")})
    print("  k | keys | trials | grabbed at start | first update out of the hit reaction (s) | first update in the keys' own state (s) | moved after 1 s | after 3 s | after 6 s | player states during the keys")
    for (k, v) in sorted(cells):
        tr = cells[(k, v)]
        allsigs = sorted({s for t in tr for s in t["sigs"]})
        g = lambda f: [t[f] / 60 if f in ("leave", "moving") and t[f] is not None else t[f] for t in tr if t[f] is not None]
        print(f"  {k} | {v} | {len(tr)} | {sum(bool(t['grabbed']) for t in tr)} | {fmt(mean_ci(g('leave')), 2)} | {fmt(mean_ci(g('moving')), 2)} | {fmt(mean_ci(g('m1')), 2)} | "
              f"{fmt(mean_ci(g('m3')), 2)} | {fmt(mean_ci(g('moved')), 2)} | {', '.join(allsigs)}")


def part_trip(runs):
    print("## trip: batches of 40 sprinters chasing the standing player 8 to 12 tiles away (7 s each)")
    tot_w = tot_u = tot_odd = tot_benign = 0
    per = []
    odd_keys = defaultdict(int)
    for run in runs:
        for tag in run.tags("trip_"):
            te = run.by_tag[tag].get("trial_end")
            if not te:
                continue
            te = te[0]
            tot_w += te["walking_updates"]
            tot_u += te["zombie_updates"]
            events = run.by_tag[tag].get("odd", [])
            benign = [o for o in events if (o["t"] <= 10 and o["key"].startswith("nil/")) or o["key"].startswith("ZombieFaceTargetState")]
            tot_benign += len(benign)
            tot_odd += max(te["odd"] - len(benign), 0)
            per.append((run.session, te["walking_updates"], te["odd"]))
            for o in events:
                odd_keys[o["key"]] += 1
    print(f"  batches {len(per)}; zombie-updates {tot_u}; walking updates (walk toward, path find, lunge) {tot_w}; flagged changes outside the first 10 updates and the face-target state: {tot_odd} (the others, {tot_benign}, are zombies with no state in their first updates and one face-target state)")
    lo, hi = poisson_ci(tot_odd)
    if tot_w:
        print(f"  flagged changes per 750 walking updates: {tot_odd / tot_w * 750:.4f} (95% {lo / tot_w * 750:.4f} to {hi / tot_w * 750:.4f}); the source's rate would be 1.0")
    for k, v in sorted(odd_keys.items(), key=lambda x: -x[1])[:12]:
        print(f"    {k}: {v}")
    for run in runs:
        for tag in run.tags("tripcontrol_"):
            odd = run.by_tag[tag].get("odd", [])
            print(f"  positive control {run.session}: five zombies made to trip by hand at update 100; flagged: {len(odd)} ({sorted({o['key'] for o in odd})[:4]})")


def part_hurt(runs):
    print("## hurt: the player NOT in god mode, k shamblers at 2.5 tiles; wound changes until 6 or 30 s")
    cells = defaultdict(list)
    for run in runs:
        for tag in run.tags("hurt_"):
            k = int(tag.split("_")[1][1:])
            td = run.by_tag[tag]
            te = td.get("trial_end")
            w = td.get("wound", [])
            kinds = defaultdict(int)
            for r in w:
                kinds["bite" if r.get("bitten") else "laceration" if r.get("cut") else "scratch" if r.get("scratched") else "deep" if r.get("deep") else "other"] += 1
            cells[k].append({"n": len(w), "first": w[0]["t"] / 60 if w else None, "gaps": [(b["t"] - a["t"]) / 60 for a, b in zip(w, w[1:])], "kinds": kinds,
                             "dead": bool(te and te[0]["dead"]), "dd": any(r.get("dd") for r in w), "att": [r["att"] for r in w]})
    for k in sorted(cells):
        tr = cells[k]
        kinds = defaultdict(int)
        for t in tr:
            for a, b in t["kinds"].items():
                kinds[a] += b
        gaps = [g for t in tr for g in t["gaps"]]
        print(f"  k={k}: trials {len(tr)}; wounds per trial {fmt(mean_ci([t['n'] for t in tr]), 1)}; first wound at s {fmt(mean_ci([t['first'] for t in tr]), 2)}; gap s {fmt(mean_ci(gaps), 2)}; "
              f"kinds {dict(kinds)}; deaths {sum(t['dead'] for t in tr)}; drag-down flagged {sum(t['dd'] for t in tr)}")


def part_dd(runs):
    print("## dd: one fatal cell per session (the player not in god mode); seconds are from the cell's start; attack = the first zombie's attack state")
    cells = defaultdict(list)
    for run in runs:
        for tag in run.tags("dd"):
            td = run.by_tag[tag]
            te = td.get("trial_end")
            if not te:
                continue
            te = te[0]
            att = [r["t"] for r in td.get("zt", []) if r["to"] == "A"]
            dd = td.get("dd", [{}])[0] if td.get("dd") else None
            hit = next((r["t"] for r in td.get("pt", []) if "HitReaction" in r["sig"]), None)
            ground = next((r["t"] for r in td.get("pt", []) if r["sig"].startswith("OnGround") or r["sig"].startswith("FallDown")), None)
            eat = None
            if te.get("dead"):
                want = te["dead"] + 240
                cand = [s for s in td.get("s", []) if abs(s["t"] - want) <= 3]
                if cand:
                    zs = parse_sample(cand[0])
                    pr = pairs(zs)
                    eat = {"eating": sum(1 for z in zs if z[3] == "E"), "n": len(zs), "p06": sum(d < 0.6 for d in pr), "min_pair": min(pr) if pr else None,
                           "median_d": statistics.median([math.hypot(z[1] - cand[0]["px"], z[2] - cand[0]["py"]) for z in zs])}
            cells[(te["opt"], te["k"], te["speed"], te["keys"] + ("+late" if "_late" in tag else ""), "nodebug" not in tag)].append(
                {"dd": te.get("dd"), "dead": te.get("dead"), "att0": min(att) if att else None, "hit": hit, "ground": ground, "att_at_dd": dd.get("att") if dd else None,
                 "run": run.name, "px": te["px"], "py": te["py"], "session": run.session, "eat": eat})
    print("  opt | k | speed | keys | -debug | runs | drag-down seen | first attack s | first hit reaction s | drag-down s | attackers at drag-down | on the ground s | dead s | player at end (tiles from start) | died")
    for key in sorted(cells):
        tr = cells[key]
        n_dd = sum(t["dd"] is not None for t in tr)
        lo, hi = wilson(n_dd, len(tr))
        s = lambda f: [t[f] / 60 for t in tr if t[f] is not None]
        mv = [math.hypot(t["px"], t["py"]) for t in tr]
        print(f"  {key[0]} | {key[1]} | {key[2]} | {key[3]} | {'yes' if key[4] else 'no'} | {len(tr)} | {n_dd} of {len(tr)} (95% {lo:.2f} to {hi:.2f}) | {fmt(mean_ci(s('att0')), 2)} | {fmt(mean_ci(s('hit')), 2)} | "
              f"{fmt(mean_ci(s('dd')), 2)} | {fmt(mean_ci([t['att_at_dd'] for t in tr if t['att_at_dd'] is not None]), 1)} | {fmt(mean_ci(s('ground')), 2)} | {fmt(mean_ci(s('dead')), 2)} | {fmt(mean_ci(mv), 1)} | {sum(t['dead'] is not None for t in tr)} of {len(tr)}")
    print("\n  after the death (4 s later): the crowd round the body")
    print("  opt | k | speed | runs | zombies eating | pairs <0.6 | nearest pair | median distance to the body")
    for key in sorted(cells):
        tr = [t for t in cells[key] if t["eat"]]
        if len(tr) < 1 or key[3] != "none":
            continue
        g = lambda f: [t["eat"][f] for t in tr if t["eat"][f] is not None]
        print(f"  {key[0]} | {key[1]} | {key[2]} | {len(tr)} | {fmt(mean_ci(g('eating')), 1)} of {tr[0]['eat']['n']} | {fmt(mean_ci(g('p06')), 1)} | {fmt(mean_ci(g('min_pair')), 3)} | {fmt(mean_ci(g('median_d')), 2)}")


THRESHOLD = {1: 2, 2: 3, 3: 6}      # the zombies attacking at one moment that drag a player down, by the Strength option (SB-Z2)
BITE_DELAY = 33                       # updates from an attack's start to the flag


def part_model(runs):
    """The spec's drag-down model against every fatal cell: an attack's bite lands BITE_DELAY updates after the attack begins (if the attack is still on); the flag turns true at the first
    landing at which THRESHOLD[option] zombies are in the attack state together, and not otherwise. A cell whose keys change who attacks (running away, the shove) is listed, not scored."""
    print("## model: drag-down = a bite lands (33 updates into an attack) while THRESHOLD zombies attack together (spec CR6), against every fatal cell")
    ok = bad = 0
    for run in runs:
        for tag in run.tags("dd"):
            td = run.by_tag[tag]
            te = td["trial_end"][0]
            limit = THRESHOLD[te["opt"]]
            spans, open_at = [], {}
            for r_ in td.get("zt", []):
                if r_["from"] == "A" and r_["z"] in open_at:
                    spans.append((open_at.pop(r_["z"]), r_["t"]))
                if r_["to"] == "A":
                    open_at[r_["z"]] = r_["t"]
            spans += [(s, 10 ** 9) for s in open_at.values()]
            pred = None
            for s, e in sorted(spans):
                land = s + BITE_DELAY
                if e > land and sum(1 for s2, e2 in spans if s2 <= land + 1 and e2 > land) >= limit:
                    pred = land
                    break
            seen = te.get("dd")
            if te["keys"] in ("shift_w", "space"):
                print(f"  {tag}: keys {te['keys']}: not scored (the player's own action changes who attacks); flag {seen}, model {pred}")
                continue
            if (pred is None) == (seen is None) and (pred is None or abs(pred - seen) <= 2):
                ok += 1
            else:
                bad += 1
                print(f"  DIFFERS {tag}: flag {seen}, model {pred}")
    print(f"  model right in {ok} cells, wrong in {bad}")


def part_spread(runs):
    print("## spread: the same number per session (the stock's own noise: the interval of a rate must use the sessions, not the trials)")
    gaps, firsts, pairs20, near20 = defaultdict(lambda: defaultdict(list)), defaultdict(lambda: defaultdict(list)), defaultdict(lambda: defaultdict(list)), defaultdict(lambda: defaultdict(list))
    for run in runs:
        for tag in run.tags("att_"):
            k = int(tag.split("_")[1][1:])
            starts, _ = attack_runs(run.by_tag[tag])
            gaps[k][run.session] += [(b - a) / 60 for s in starts.values() for a, b in zip(s, s[1:])]
        for tag in run.tags("sep_"):
            cell = tag.rsplit("_r", 1)[0]
            m = sep_metrics(run.by_tag[tag]["s"]).get(20)
            if m:
                pairs20[cell][run.session].append(m["p06"])
                near20[cell][run.session].append(m["min_pair"])
    def show(title, data, digits):
        print(f"  {title}")
        for key in sorted(data):
            per = {s: statistics.fmean(v) for s, v in data[key].items() if v}
            if len(per) < 2:
                continue
            within = statistics.fmean([statistics.pstdev(v) for v in data[key].values() if len(v) > 1] or [float('nan')])
            print(f"    {key}: sessions {len(per)}; per-session means {', '.join(f'{x:.{digits}f}' for x in per.values())}; sd between {statistics.stdev(per.values()):.{digits}f}; sd of single values inside a session {within:.{digits}f}")
    show("attack gap of one zombie, s (mean per session)", gaps, 3)
    show("pairs closer than 0.6 at 20 s", pairs20, 1)
    show("nearest pair at 20 s", near20, 3)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("runs", nargs="*")
    ap.add_argument("--part", default="all")
    ap.add_argument("--ours", action="store_true")
    a = ap.parse_args()
    runs = [Run(p) for p in run_paths(a)]
    print(f"{len(runs)} runs: {', '.join(r.name for r in runs)}\n")
    ours = None
    if a.ours:
        ours = {}
        for label, rel in (("2026-11-17 release build", "crowd"), ("2026-11-22 release build", "crowd_zc")):
            f = ROOT / ".local/ui/ours_today" / rel / "result.json"
            if f.exists():
                ours[label] = json.loads(f.read_text())["phases"]
    for name, fn in (("sep", lambda: part_sep(runs, ours)), ("att", lambda: part_att(runs)), ("keys", lambda: part_keys(runs)), ("trip", lambda: part_trip(runs)),
                     ("hurt", lambda: part_hurt(runs)), ("dd", lambda: part_dd(runs)), ("model", lambda: part_model(runs)), ("spread", lambda: part_spread(runs))):
        if a.part in ("all", name):
            fn()
            print()


if __name__ == "__main__":
    main()
