#!/usr/bin/env python3
"""Static name census of the shipped Lua (class A data read only to find which engine names it can call): for every Lua file of the install,
the global-function-call names and the method names (after a colon or a dot) it uses, written to .local/ui/static-lua.json (not committed).
Names only; no Lua text is kept. Used with the client surface (surface rows of a ui_oracle run) to list which engine names exist."""
import json, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
LUA = ROOT / ".local" / "oracle-install" / "media" / "lua"
CALL = re.compile(r"(?<![\w.:])([A-Za-z_][A-Za-z0-9_]*)\s*\(")
METH = re.compile(r"[:.]([A-Za-z_][A-Za-z0-9_]*)\s*\(")
STRIP_COMMENT = re.compile(r"--.*$")

def names(path):
    calls, meths = set(), set()
    for line in path.read_text(errors="replace").splitlines():
        line = STRIP_COMMENT.sub("", line)
        if line.lstrip().startswith("function ") or " function " in line:
            line_calls = CALL.findall(re.sub(r"function\s+[\w.:]+\s*\(", "function(", line))
        else:
            line_calls = CALL.findall(line)
        calls.update(line_calls)
        meths.update(METH.findall(line))
    return sorted(calls), sorted(meths)

def main():
    out = {}
    for ctx in ("client", "shared", "server"):
        for f in sorted((LUA / ctx).rglob("*.lua")):
            c, m = names(f)
            out[str(f.relative_to(LUA))] = {"calls": c, "methods": m}
    dest = ROOT / ".local" / "ui" / "static-lua.json"
    dest.write_text(json.dumps(out))
    print(len(out), "files ->", dest)

if __name__ == "__main__":
    main()
