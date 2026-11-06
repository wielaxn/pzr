#!/usr/bin/env python3
"""Join probe files into one script: the first file raw (the library, its locals stay visible), every other file in its own do ... end block.
usage: join.py OUT.lua LIB.lua PROBE.lua..."""
import sys
out, lib, probes = sys.argv[1], sys.argv[2], sys.argv[3:]
parts = [open(lib).read()]
for p in probes:
    parts.append("do\n-- ==== " + p + "\n" + open(p).read() + "\nend\n")
open(out, "w").write("\n".join(parts))
