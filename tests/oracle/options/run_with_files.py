#!/usr/bin/env python3
"""Run the explore oracle scenario with extra files placed in the scratch cache folder before the server starts.

Usage: run_with_files.py [--file REL=LOCALFILE ...] [--ini-extra LOCALFILE] -- <arguments of tools/oracle/run.py>

--file REL=LOCALFILE   copy LOCALFILE to <cachedir>/REL (REL such as Server/pzr_oracle_SandboxVars.lua or options.ini)
--tree REL=LOCALDIR    copy every file under LOCALDIR to <cachedir>/REL/... (a save folder kept from an earlier run)
--ini-extra LOCALFILE  text appended to the generated Server/pzr_oracle.ini (the runner writes the file after the
                       --file copies, so a Server/pzr_oracle.ini given with --file would be overwritten)
The runner itself is not changed: this wrapper sets its module-level tables before calling its main().
"""
import argparse, importlib.util, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
spec = importlib.util.spec_from_file_location("oracle_run", ROOT / "tools" / "oracle" / "run.py")
run = importlib.util.module_from_spec(spec)
spec.loader.exec_module(run)


def main():
    argv = sys.argv[1:]
    split = argv.index("--") if "--" in argv else len(argv)
    ap = argparse.ArgumentParser()
    ap.add_argument("--file", action="append", default=[])
    ap.add_argument("--ini-extra", default=None)
    ap.add_argument("--tree", action="append", default=[])
    mine = ap.parse_args(argv[:split])
    files = {}
    for item in mine.file:
        rel, local = item.split("=", 1)
        files[rel] = Path(local).read_bytes()
    for item in mine.tree:
        rel, local = item.split("=", 1)
        for path in sorted(Path(local).rglob("*")):
            if path.is_file():
                files[f"{rel}/{path.relative_to(local)}"] = path.read_bytes()
    run.SCENARIO_FILES["explore"] = files
    if mine.ini_extra:
        extra = Path(mine.ini_extra).read_text().replace("{", "{{").replace("}", "}}")
        run.INI = run.INI + extra + ("\n" if not extra.endswith("\n") else "")
    sys.argv = [str(ROOT / "tools" / "oracle" / "run.py")] + argv[split + 1:]
    return run.main()


if __name__ == "__main__":
    sys.exit(main())
