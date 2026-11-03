#!/usr/bin/env python3
"""usage: make_sandbox_mod.py NAME [--common] SANDBOX_OPTIONS_FILE -> $PZR_MODS/NAME with mod.info and
42/media/sandbox-options.txt (or common/media/ with --common)."""
import os, shutil, sys

root = os.environ.get("PZR_MODS", ".local/scratch/option_mods")
args = [a for a in sys.argv[1:] if a != "--common"]
name, src = args
sub = "common/media" if "--common" in sys.argv else "42/media"
d = f"{root}/{name}"
shutil.rmtree(d, ignore_errors=True)
for p in ("common/media", "42/media"):
    os.makedirs(f"{d}/{p}")
for dd in ("AnimSets", "actiongroups"):
    os.makedirs(f"{d}/common/media/{dd}")
    os.makedirs(f"{d}/42/media/{dd}")
open(f"{d}/42/mod.info", "w").write(f"name={name}\nid={name}\ndescription=scratch\n")
shutil.copy(src, f"{d}/{sub}/sandbox-options.txt")
print(d)
