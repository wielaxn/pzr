#!/usr/bin/env python3
"""Turns the `string len=N [codes]` fields of probe output into readable text. usage: decode.py FILE [grep-substring]"""
import re, sys

def dec(m):
    codes = [int(x) for x in m.group(2).split(",") if x]
    if all(32 <= c < 127 or c in (9, 10, 13) for c in codes):
        return 'S(%s)"%s"' % (m.group(1), "".join(chr(c) for c in codes).replace("\n", "\\n"))
    return m.group(0)

for line in open(sys.argv[1]):
    if len(sys.argv) > 2 and sys.argv[2] not in line:
        continue
    print(re.sub(r"string len=(\d+) \[([\d,]*)\]", dec, line.rstrip("\n"))[:1200])
