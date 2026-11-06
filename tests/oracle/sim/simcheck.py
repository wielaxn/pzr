"""Shared pieces of the sim checkers: load cases and a golden run, compare reads, report.
A checker = a model (a Python class tree mirroring the Lua API calls of the case steps, written from the spec's rules only)
plus this driver. Usage in a checker: `sys.exit(simcheck.main(Model, "items", ["capacity", "weights", "room"]))`."""
import argparse, glob, json, math, struct, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
import regen_tables  # noqa: E402  (makes the generated case files that are not committed)
CASES = ROOT / "tests" / "sim" / "cases"
GOLDEN = ROOT / ".local" / "golden" / "sim"


def f32(x):
    return struct.unpack("f", struct.pack("f", x))[0]


def load_cases(area, name):
    if Path(name).exists():          # a path (random scenario files live under .local/)
        return [json.loads(l) for l in Path(name).read_text().splitlines() if l.strip() and not l.startswith("#")]
    regen_tables.require(CASES / area / f"{name}.jsonl", ROOT)
    return [json.loads(l) for l in (CASES / area / f"{name}.jsonl").read_text().splitlines() if l.strip() and not l.startswith("#")]


def latest_run(run_name):
    runs = sorted(glob.glob(str(GOLDEN / run_name / "2026*")))
    if not runs:
        raise SystemExit(f"no valid golden run for {run_name}; run tools/oracle/sim.py --cases ... --id {run_name} --bot")
    return Path(runs[-1])


def load_results(run_name):
    run = latest_run(run_name)
    rows = [json.loads(l) for l in (run / "out.jsonl").read_text().splitlines()]
    return run.name, {r["id"]: r for r in rows if r.get("format") == "pzr-sim-result/1"}


def same(a, b, tol=0.0, rtol=0.0):
    """Reads are bool, string, nil or number. Numbers compare as 32-bit floats (the game's own) unless tol is given."""
    if isinstance(a, bool) or isinstance(b, bool) or isinstance(a, str) or isinstance(b, str) or a is None or b is None:
        return a == b
    if rtol:
        return abs(a - b) <= rtol * max(abs(a), abs(b))
    if tol:
        return abs(a - b) <= tol
    return f32(a) == f32(b)


def compare(case, model_reads, oracle):
    if oracle is None:
        return "no oracle result"
    if not oracle["ok"]:
        return f"oracle error: {oracle.get('error')}"
    want = oracle["reads"]
    if len(want) != len(model_reads):
        return f"read count: oracle {len(want)} model {len(model_reads)}"
    for i, (m, o) in enumerate(zip(model_reads, want)):
        if not same(m, o, case.get("tol", 0.0), case.get("rtol", {}).get(str(i), 0.0)):
            return f"read {i}: oracle {o!r} model {m!r}"
    return None


def main(run_model, area, names, prefix=None, show=12):
    ap = argparse.ArgumentParser()
    ap.add_argument("--show", type=int, default=show)
    ap.add_argument("--only", default=None, help="substring of the case id")
    args = ap.parse_args()
    total = bad = 0
    for name in names:
        run_name = f"{prefix or area}_{name}"
        run_id, results = load_results(run_name)
        cases = load_cases(area, name)
        failures = []
        for case in cases:
            if args.only and args.only not in case["id"]:
                continue
            try:
                reads = run_model(case, results.get(case["id"]))
            except Exception as e:  # a model error is a failure of the model, shown as such
                reads, err = [], f"model raised {type(e).__name__}: {e}"
            else:
                err = None
            msg = err or compare(case, reads, results.get(case["id"]))
            total += 1
            if msg:
                bad += 1
                failures.append((case["id"], case.get("rule"), msg))
        print(f"{name}: {len(cases)} cases, golden {run_id}, {len(failures)} differ")
        for cid, rule, msg in failures[: args.show]:
            print(f"   {cid} [{rule}]: {msg}")
    print(f"TOTAL {total} cases, {bad} differ")
    return 1 if bad else 0
