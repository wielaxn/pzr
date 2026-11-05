#!/usr/bin/env python3
"""Computes the three login checksums (Lua, script, animation) from an install and compares them with a capture's.

    python3 tests/oracle/protocol/checksum_digest.py [--install DIR] [--capture .local/captures/cap12]

Each digest is the MD5 of the bytes of a list of files joined together, with every carriage return (0x0D) left out; the
lists are defined in spec/protocol/checksum.md. Written for this project (spec writer research); standard library only.
"""
import argparse
import hashlib
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "protocol"))


def walk(install: Path, sub: str, suffixes: tuple[str, ...]) -> list[str]:
    out = []
    for dp, _dn, fn in os.walk(install / sub):
        for f in fn:
            if f.lower().endswith(suffixes):
                out.append(os.path.relpath(os.path.join(dp, f), install).replace(os.sep, "/"))
    return out


def digest(install: Path, rel_paths: list[str]) -> str:
    md = hashlib.md5()
    for rel in rel_paths:
        md.update((install / rel).read_bytes().replace(b"\r", b""))
    return md.hexdigest()


def lua_list(install: Path) -> list[str]:
    out = []
    for part in ("shared", "client", "server"):
        out += sorted(walk(install, f"media/lua/{part}", (".lua",)), key=str.lower)
    return out


def script_list(install: Path) -> list[str]:
    by_lower = {p.lower(): p for p in walk(install, "media/scripts", (".txt",))}

    def key(lowered: str):
        return (0 if lowered.rsplit("/", 1)[-1].startswith("template_") else 1, lowered)
    return [by_lower[k] for k in sorted(by_lower, key=key)]


def anim_list(install: Path) -> list[str]:
    files = walk(install, "media/AnimSets", ("",)) + walk(install, "media/actiongroups", ("",))
    return sorted(files, key=str.lower)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--install", type=Path, default=ROOT / ".local" / "oracle-install")
    ap.add_argument("--capture", type=Path, default=ROOT / ".local" / "captures" / "cap12")
    args = ap.parse_args()
    import bot
    want = bot.checksums_from_capture(str(args.capture))
    got = {"lua": digest(args.install, lua_list(args.install)), "script": digest(args.install, script_list(args.install)),
           "anim": digest(args.install, anim_list(args.install))}
    ok = True
    for k in ("lua", "script", "anim"):
        same = got[k] == want[k]
        ok &= same
        print(f"{k:7} computed {got[k]} capture {want[k]} {'OK' if same else 'DIFFERENT'}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
