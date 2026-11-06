#!/usr/bin/env python3
"""Join several animals probes into one script (each in its own do ... end block) so one server start runs them all.
usage: session.py OUT.lua PROBE.lua..."""
import sys
out = sys.argv[1]
parts = []
for p in sys.argv[2:]:
    parts.append("do\n-- ==== " + p + "\n" + open(p).read() + "\nend\n")
open(out, "w").write("\n".join(parts))
