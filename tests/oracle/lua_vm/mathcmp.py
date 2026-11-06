#!/usr/bin/env python3
"""Compares the game's math results (probe m01_math output) with the oracle JRE's Math and StrictMath and with Python's math.

    python3 tests/oracle/lua_vm/mathcmp.py .local/lua_vm/m01_math.txt

Reads the "M fn args | result | %.17g | %.15g | %.16g | %.17f | concat" lines, writes the inputs to a file for
tests/oracle/lua_vm/java/Ref.java (mode math), runs it with the oracle JRE and prints, per function, how many results equal
Math (intrinsics), StrictMath (fdlibm), Python/libm, and the rows that match none. Standard library only.
"""
import math, re, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
JAVA = ROOT / ".local/oracle-install/jre64/bin/java"
CLASSES = ROOT / ".local/lua_vm/java"


def num(t):
    t = t.strip()
    return {"inf": math.inf, "-inf": -math.inf, "nan": math.nan}.get(t) if t in ("inf", "-inf", "nan") else float(t)


def parse(path):
    rows = []
    for line in open(path):
        m = re.match(r"M (\w+) ([^|]*?) ?\| (.*)$", line.rstrip("\n"))
        if not m:
            continue
        fn, ins, rest = m.groups()
        parts = [p.strip() for p in rest.split(" | ")]
        rows.append((fn, ins.split(), parts))
    return rows


def py(fn, a):
    f = {"sin": math.sin, "cos": math.cos, "tan": math.tan, "exp": math.exp, "log": math.log, "atan": math.atan, "sqrt": math.sqrt,
         "floor": math.floor, "ceil": math.ceil, "asin": math.asin, "acos": math.acos, "sinh": math.sinh, "cosh": math.cosh,
         "tanh": math.tanh, "log10": math.log10, "deg": math.degrees, "rad": math.radians, "cbrt": getattr(math, "cbrt", None)}.get(fn)
    try:
        if fn == "atan2": return math.atan2(a[0], a[1])
        if fn == "pow": return math.pow(a[0], a[1])
        if fn == "fmod": return math.fmod(a[0], a[1])
        return float(f(a[0])) if f else None
    except (ValueError, OverflowError, ZeroDivisionError):
        return math.nan


def same(a, b):
    if a is None or b is None: return False
    if math.isnan(a) and math.isnan(b): return True
    return a == b and math.copysign(1, a) == math.copysign(1, b) if a == 0 else a == b


def main(path):
    rows = parse(path)
    work = ROOT / ".local/lua_vm/mathcmp_in.txt"
    work.write_text("".join(f"{fn} {' '.join(ins)}\n" for fn, ins, _ in rows))
    res = subprocess.run([str(JAVA), "-cp", str(CLASSES), "Ref", "math", str(work)], capture_output=True, text=True).stdout.splitlines()
    stats, odd = {}, []
    for (fn, ins, parts), ref in zip(rows, res):
        refm, refs = [x.strip() for x in ref.split(" | ")][-2:]
        if len(parts) < 2 or parts[0] in ("MISSING", "ERR"):
            continue
        got = num(parts[0]) if parts[0] not in ("nan",) else math.nan
        a = [num(x) for x in ins]
        s = stats.setdefault(fn, [0, 0, 0, 0, 0])
        s[0] += 1
        jm, js = num(refm) if refm != "?" else None, num(refs) if refs != "?" else None
        pm = py(fn, a)
        s[1] += same(got, jm); s[2] += same(got, js); s[3] += same(got, pm)
        if not (same(got, jm) or same(got, js) or same(got, pm)):
            s[4] += 1; odd.append((fn, ins, parts[0], refm, refs, pm))
    print("fn          n   =Math  =StrictMath  =Python  =none")
    for fn, s in sorted(stats.items()):
        print(f"{fn:8} {s[0]:5} {s[1]:6} {s[2]:11} {s[3]:8} {s[4]:6}")
    for o in odd[:60]:
        print("NONE", o)


if __name__ == "__main__":
    main(sys.argv[1])
