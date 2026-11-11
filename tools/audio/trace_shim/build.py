#!/usr/bin/env python3
"""Builds the call-trace shim (`libpzr_audio_trace.so`) for the stock client's FMOD bridge.

    python3 tools/audio/trace_shim/build.py [--install DIR] [--out-dir DIR]

Reads the names the install's bridge library imports (`nm -D --undefined-only`, the public FMOD API names; nothing is copied from it),
generates one stub per name (gen_stubs.py), compiles it with the C sources of this folder and writes the shared library to
`.local/audio/trace_shim/` (gitignored). The install comes from `.local/config.toml` ([install] oracle). Python 3.11+, gcc or clang.
"""
import argparse
import subprocess
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
BRIDGE = "libfmodintegration64.so"
OUTPUT_NAME = "libpzr_audio_trace.so"


def compiler():
    for name in ("gcc", "cc", "clang"):
        if subprocess.run(["which", name], capture_output=True).returncode == 0:
            return name
    sys.exit("no C compiler (gcc, cc or clang) found")


def default_install():
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    return Path(cfg["install"]["oracle"])


def build(install, out_dir):
    bridge = install / "natives" / BRIDGE
    if not bridge.exists():
        sys.exit(f"missing {bridge}")
    out_dir.mkdir(parents=True, exist_ok=True)
    imports = out_dir / "imports.txt"
    imports.write_text(subprocess.run(["nm", "-D", "--undefined-only", str(bridge)], capture_output=True, text=True, check=True).stdout)
    subprocess.run([sys.executable, str(HERE / "gen_stubs.py"), "--imports", str(imports), "--api", str(HERE / "api.tsv"),
                    "--out-dir", str(out_dir)], check=True)
    library = out_dir / OUTPUT_NAME
    cmd = [compiler(), "-shared", "-fPIC", "-O2", "-Wall", "-Wextra", "-Wno-unused-parameter", "-fvisibility=hidden", "-I", str(HERE),
           "-o", str(library), str(HERE / "trace_shim.c"), str(HERE / "common.S"), str(out_dir / "stubs.S"), str(out_dir / "table.c"),
           "-lpthread", "-ldl"]
    subprocess.run(cmd, check=True)
    print(library)
    return library


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--install", type=Path)
    ap.add_argument("--out-dir", type=Path, default=ROOT / ".local" / "audio" / "trace_shim")
    args = ap.parse_args()
    build(args.install or default_install(), args.out_dir)


if __name__ == "__main__":
    main()
