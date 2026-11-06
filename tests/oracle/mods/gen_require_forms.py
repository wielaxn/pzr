#!/usr/bin/env python3
"""Builds the invented mods of experiment M7 (spec/mods/load-rules.md, rules R1 to R3): the forms of a `require=` list that the
real Workshop mods use (trailing comma, leading backslash, CRLF line ends) and a few edge forms, to see which pieces the game
keeps and whether the mod is available. All ids and folders start with `zzr`.

usage: gen_require_forms.py OUTDIR      prints the --extra-mod arguments for tools/oracle/run.py
Standard library only.
"""
import shutil, sys
from pathlib import Path

FORMS = {
    "zzr_t1": "require=zzr_a,",            # one trailing comma
    "zzr_t2": "require=zzr_a,,",           # two trailing commas
    "zzr_t3": "require=,zzr_a",            # leading comma
    "zzr_t4": "require=,",                 # only a comma
    "zzr_t5": "require=zzr_a,\r",          # CRLF line ending after a trailing comma (written below with \r\n)
    "zzr_t6": "require=\\zzr_a,\\zzr_b,",  # the Workshop habit: a backslash before every id, trailing comma
    "zzr_t7": "require=zzr_a,,zzr_b",      # empty piece in the middle
    "zzr_t8": "require=zzr_a, ",           # trailing comma then a blank
}


def write(out, name, text):
    root = out / name / "42"
    root.mkdir(parents=True)
    (root / "mod.info").write_bytes(text.encode())
    for sub in ("AnimSets", "actiongroups"):
        (out / name / "42" / "media" / sub).mkdir(parents=True)
        (out / name / "common" / "media" / sub).mkdir(parents=True)


def main():
    out = Path(sys.argv[1])
    shutil.rmtree(out, ignore_errors=True)
    for name in ("zzr_a", "zzr_b"):
        write(out, name, f"name={name}\nid={name}\n")
    for name, line in FORMS.items():
        crlf = name == "zzr_t5"
        eol = "\r\n" if crlf else "\n"
        write(out, name, f"name={name}{eol}id={name}{eol}{line.rstrip(chr(13))}{eol}")
    # the order the mods are listed in Mods= : requirements last so the forms are tested on their own
    print(" ".join(f"--extra-mod {out / n}" for n in ["zzr_a", "zzr_b", *FORMS]))


if __name__ == "__main__":
    main()
