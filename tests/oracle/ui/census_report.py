#!/usr/bin/env python3
"""Reads the `census` rows of a ui_oracle run (.local/ui/<run>/mod_output.jsonl) and writes
  .local/ui/census-full.tsv    one row per wrapped name that was called: group, class, name, total calls, calls per frame in each phase, argument kinds
  .local/ui/census-events.tsv  one row per event: total firings, per frame, argument kinds
  spec/ui/call-census.md       (with --md) names and counts only, no game text: the table committed to the repository
Usage: census_report.py RUN_DIR [--md] [--surface SURFACE.tsv]"""
import argparse, json, sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
FRAME_EVENT = "OnRenderTick"
GROUPS = {"M": "instance method", "S": "class-table function", "G": "global function", "L": "library function", "C": "Lua callback"}


def load(run):
    rows = [json.loads(l) for l in (Path(run) / "mod_output.jsonl").read_text().splitlines() if l.strip()]
    names, sigs, phases, calls, ev, evsig, span = {}, {}, [], defaultdict(dict), defaultdict(dict), {}, {}
    for r in rows:
        if r.get("kind") != "census":
            continue
        ph = r["ph"]
        if ph not in phases:
            phases.append(ph)
        names.update(r.get("names", {}))
        sigs.update(r.get("sigs", {}))
        for k, v in r.get("calls", {}).items():
            calls[ph][k] = calls[ph].get(k, 0) + v
        for k, v in r.get("ev", {}).items():
            ev[ph][k] = ev[ph].get(k, 0) + v
        evsig.update(r.get("evsigs", {}))
        span[ph] = span.get(ph, 0) + r.get("span_ms", 0)
    # ids are assigned in the order the mod walks the class tables, which differs from run to run: key everything by the label
    calls2 = defaultdict(dict)
    for ph in calls:
        for k, v in calls[ph].items():
            calls2[ph][names[k]] = v
    sigs2 = {names[k]: v for k, v in sigs.items() if k in names}
    return phases, {lab: lab for lab in names.values()}, sigs2, calls2, ev, evsig, span


HARNESS = ("getFileWriter", "getFileReader", "getTimestampMs")
HARNESS_CLASSES = ("LuaFileWriter", "LuaFileReader", "kahlua.vm.Coroutine")


def is_harness(label):
    """Calls the probe mod itself makes (file output, input polling): not part of the interface Lua's use of the engine."""
    g, cls, nm = split_name(label)
    return nm in HARNESS and g == "G" or any(h in cls for h in HARNESS_CLASSES)


def split_name(label):
    group, rest = label.split("|", 1)
    cls, _, name = rest.rpartition("|")
    return group, cls, name


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run", nargs="+")
    ap.add_argument("--md", action="store_true")
    ap.add_argument("--merge-runs", action="store_true", help="runs of the same script: add the counts of equal phases (the union of names; the world differs a little from run to run)")
    args = ap.parse_args()
    phases, names, sigs, calls, ev, evsig, span = [], {}, {}, {}, {}, {}, {}
    for run in args.run:
        p, n, s, c, e, es, sp = load(run)
        for ph in p:
            tag = ph
            if args.merge_runs and ph in phases:
                for k, v in c[ph].items():
                    calls[ph][k] = calls[ph].get(k, 0) + v
                for k, v in e[ph].items():
                    ev[ph][k] = ev[ph].get(k, 0) + v
                span[ph] += sp[ph]
                continue
            while tag in phases:
                tag += "'"
            phases.append(tag)
            calls[tag], ev[tag], span[tag] = c[ph], e[ph], sp[ph]
        names.update(n)
        sigs.update(s)
        evsig.update(es)
    out = ROOT / ".local" / "ui"
    out.mkdir(parents=True, exist_ok=True)
    frames = {ph: max(ev[ph].get(FRAME_EVENT, 0), ev[ph].get("OnPostRender", 0)) for ph in phases}
    total = defaultdict(int)
    for k in [k for k, v in names.items() if is_harness(v)]:
        for ph in phases:
            calls[ph].pop(k, None)
    for ph in phases:
        for k, v in calls[ph].items():
            total[k] += v
    with open(out / "census-full.tsv", "w") as f:
        f.write("group\tclass\tname\ttotal\t" + "\t".join(phases) + "\tkinds\n")
        for k in sorted(total, key=lambda k: -total[k]):
            g, cls, nm = split_name(names[k])
            per = [f"{calls[ph].get(k, 0) / frames[ph]:.3f}" if frames[ph] else str(calls[ph].get(k, 0)) for ph in phases]
            f.write(f"{g}\t{cls}\t{nm}\t{total[k]}\t" + "\t".join(per) + "\t" + " ; ".join(sigs.get(k, [])) + "\n")
    with open(out / "census-events.tsv", "w") as f:
        f.write("event\ttotal\t" + "\t".join(phases) + "\tkinds\n")
        evs = sorted({e for ph in phases for e in ev[ph]})
        for e in evs:
            per = [f"{ev[ph].get(e, 0) / frames[ph]:.3f}" if frames[ph] else str(ev[ph].get(e, 0)) for ph in phases]
            f.write(e + "\t" + str(sum(ev[ph].get(e, 0) for ph in phases)) + "\t" + "\t".join(per) + "\t" + " ; ".join(evsig.get(e, [])) + "\n")
    (out / "census-run.txt").write_text(" ".join(Path(r).name for r in args.run) + "\n")
    with open(out / "census-phases.tsv", "w") as f:
        f.write("phase\tframes\twall_ms\n")
        for ph in phases:
            f.write(f"{ph}\t{frames[ph]}\t{span[ph]}\n")
    print(f"{len(total)} distinct names called; phases {len(phases)}; frames per phase {frames}")
    print({g: sum(1 for k in total if split_name(names[k])[0] == g) for g in GROUPS})


if __name__ == "__main__":
    main()
