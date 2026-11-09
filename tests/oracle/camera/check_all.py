#!/usr/bin/env python3
"""Run every camera checker over one suite output: python3 tests/oracle/camera/check_all.py <mod_output.jsonl>. Exit status 1 when any checker fails."""
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
status = 0
for name, extra in (("check_follow.py", ["--tag-prefix", "f_"]), ("check_zoom.py", []), ("check_pan.py", []), ("check_speeds.py", [])):
    print("=== " + name)
    r = subprocess.run([sys.executable, str(HERE / name), sys.argv[1], *extra])
    status |= r.returncode != 0
sys.exit(status)
