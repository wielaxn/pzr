#!/usr/bin/env python3
"""Per-tick benchmark of two patched LuaJIT builds side by side (step 6.1g; spike code).

The step 2.7 driver (spikes/lua-load/analysis/pertick_driver.py, unchanged) with two more variants:
  G0  per-tick runner built against the tree of build.sh variant g0 (before the change), JIT on
  G1  the same against variant g1 (after), JIT on
  H0 / H1  the same two builds with the JIT off
Build the runners first (the copy of the spike source, one target dir per variant):
    copy=.local/ljp-pertick-g1; mkdir -p $copy; cp -r spikes/lua-load/{Cargo.toml,Cargo.lock,src,analysis} $copy/
    (cd $copy && LUA_VARIANT=ljp_g1 CARGO_TARGET_DIR=$PWD/target-E cargo build --release --features luajit \
        --config 'patch.crates-io.luajit-src.path="<repo>/.local/spikes/luajit-patches/luajit-src-g1"')
Usage: python3 -I pertick_pair.py run --out FILE --reps 7 --variants G0,G1 --workloads events_tick,... | summary FILE
The variant names G0/G1 and their trees are set with the environment variables PERTICK_G0 and PERTICK_G1 (default g0, g1).
"""
import importlib.util, os, sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
spec = importlib.util.spec_from_file_location("driver", os.path.join(ROOT, "spikes/lua-load/analysis/pertick_driver.py"))
driver = importlib.util.module_from_spec(spec)
spec.loader.exec_module(driver)
for name, env in (("0", "PERTICK_G0"), ("1", "PERTICK_G1")):
    tag = os.environ.get(env, "g" + name)
    binary = os.path.join(ROOT, f".local/ljp-pertick-{tag}/target-E/release/lua-load-spike")
    driver.VARIANTS["G" + name] = (binary, ["--setup", "game"], {})
    driver.VARIANTS["H" + name] = (binary, ["--setup", "game"], {"PZR_JIT": "off"})


def summary(path):
    import json, statistics
    rows = [json.loads(l) for l in open(path) if l.strip()]
    rows = [r for r in rows if "median_us" in r]
    by = {}
    for r in rows:
        by.setdefault((r["workload"], r["variant_name"]), []).append(r["median_us"])
    med = lambda w, v: statistics.median(by[(w, v)]) if by.get((w, v)) else None
    print("| workload | before, JIT on | after, JIT on | after / before | before, JIT off | after, JIT off | after / before |")
    print("|---|---|---|---|---|---|---|")
    for w in sorted({k[0] for k in by}):
        cells = [med(w, v) for v in ("G0", "G1")]
        offs = [med(w, v) for v in ("H0", "H1")]
        f = lambda x: f"{x:.2f}" if x else "-"
        r1 = f"{cells[1] / cells[0]:.3f}" if all(cells) else "-"
        r2 = f"{offs[1] / offs[0]:.3f}" if all(offs) else "-"
        print(f"| {w} | {f(cells[0])} | {f(cells[1])} | {r1} | {f(offs[0])} | {f(offs[1])} | {r2} |")


if __name__ == "__main__":
    import argparse
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("--out", required=True)
    r.add_argument("--reps", type=int, default=7)
    r.add_argument("--workloads", required=True)
    r.add_argument("--variants", default="G0,G1")
    r.add_argument("--ticks", type=int, default=2000)
    r.add_argument("--warmup", type=int, default=500)
    r.add_argument("--extra", default="")
    r.add_argument("--tag", default="")
    r.add_argument("--max-wait", type=int, default=600)
    r.add_argument("--timeout", type=int, default=600)
    sub.add_parser("summary").add_argument("file")
    a = ap.parse_args()
    if a.cmd == "run":
        driver.cmd_run(a)
    else:
        summary(a.file)
