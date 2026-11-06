#!/usr/bin/env python3
"""Submit a Lua block to the persistent combat server (tests/oracle/zombies/navrun.py serve --queue .local/combat/queue).
usage: q.py NAME FILE.lua [--wait S]   prepends tests/oracle/combat_wave/lib.lua, writes the output to .local/combat/results/NAME.out and prints it."""
import sys, time, argparse
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
Q = ROOT / ".local" / "combat" / "queue"
R = ROOT / ".local" / "combat" / "results"
ap = argparse.ArgumentParser()
ap.add_argument("name"); ap.add_argument("file"); ap.add_argument("--wait", type=int, default=120); ap.add_argument("--max-lines", type=int, default=200)
a = ap.parse_args()
R.mkdir(parents=True, exist_ok=True)
lib = (Path(__file__).with_name("lib.lua")).read_text()
body = Path(a.file).read_text()
(Q / f"{a.name}.out").unlink(missing_ok=True)
(Q / f"{a.name}.wait").write_text(str(a.wait))
(Q / f"{a.name}.lua").write_text(lib + "\n" + body)
t0 = time.time()
while not (Q / f"{a.name}.out").exists():
    if time.time() - t0 > a.wait + 30:
        print("timeout"); sys.exit(2)
    time.sleep(0.5)
txt = (Q / f"{a.name}.out").read_text()
(R / f"{a.name}.out").write_text(txt)
lines = txt.splitlines()
print("\n".join(lines[: a.max_lines]))
if len(lines) > a.max_lines: print(f"... {len(lines) - a.max_lines} more lines in {R}/{a.name}.out")
sys.exit(0 if '"kind":"fin"' in txt else 1)
