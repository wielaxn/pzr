#!/usr/bin/env python3
"""Writes the E33 mod (mod id T48) into a scratch folder: the invented script file in the mod's version folder.

    python3 tests/oracle/legacy/make_legacy_mod.py [OUT_DIR]       (default .local/scratch/legacy_mod/T48)
"""
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
out = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / ".local" / "scratch" / "legacy_mod" / "T48"
scripts = out / "42" / "media" / "scripts"
scripts.mkdir(parents=True, exist_ok=True)
shutil.copy(ROOT / "tests" / "oracle" / "legacy" / "scripts" / "e33_legacy_kinds.txt", scripts / "e33_legacy_kinds.txt")
print(f"E33 mod written to {out}")
