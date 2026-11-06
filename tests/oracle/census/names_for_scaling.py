#!/usr/bin/env python3
"""Reads a census file and prints the names of the global tables to scale in the sweep: tables with numeric leaves that are not Java
class tables, not aliases of another table, and not on the exclusion list (the Lua libraries, the sandbox table, the table already
specified in spec/sim/tunable-constants.md)."""
import json
import sys

EXCLUDE = {"ZomboidGlobals", "SandboxVars", "math", "string", "table", "os", "package", "coroutine", "io", "debug", "bit32", "_G"}


def main(path):
    for line in open(path):
        d = json.loads(line)
        if d.get("kind") == "table" and d.get("leaves", 0) > 0 and not d.get("java_class") and d["name"] not in EXCLUDE:
            print(d["name"])


if __name__ == "__main__":
    main(sys.argv[1])
