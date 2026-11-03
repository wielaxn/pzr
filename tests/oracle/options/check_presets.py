#!/usr/bin/env python3
"""Check the shipped sandbox presets against the game: the effective values after loading each preset file on a fresh
options object equal the defaults overlaid with the file's entries (rules P1 to P3 of spec/data/sandbox-options.md).
usage: check_presets.py RUN  (an explore run of presets.lua)"""
import re, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import lib, lua_table

PRESET_DIR = lib.ROOT / ".local" / "oracle-install" / "media" / "lua" / "shared" / "Sandbox"


def resolve_calls(text):
    """Replace tonumber(Table.Key) by the number defines.lua stores under that name."""
    defines = (PRESET_DIR.parent / "defines.lua").read_text()
    def number(match):
        table, key = match.groups()
        found = re.search(rf'^{table}\.{key}\s*=\s*"([^"]+)"', defines, re.M)
        return found.group(1)
    return re.sub(r"tonumber\((\w+)\.(\w+)\)", number, text)


def flatten(table, prefix=""):
    flat = {}
    for key, value in table.items():
        if isinstance(value, dict):
            flat.update(flatten(value, prefix + key + "."))
        else:
            flat[prefix + key] = value
    return flat


def norm(value):
    """Compare numbers and booleans in the form the game prints them."""
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (int, float)):
        return repr(float(value)).rstrip("0").rstrip(".") if float(value) != int(value) else str(int(value))
    return str(value)


def main(run):
    lines = [t.split("\t") for t in lib.out_lines(run)]
    values = {}
    for f in lines:
        if f[0] == "P":
            values.setdefault(f[1], {})[f[2]] = f[3]
    apoc = values["Apocalypse"]
    diffs = total = 0
    for name in ("Apocalypse", "Outbreak", "Extinction", "Rising", "SixMonthsLater"):
        entries = flatten(lua_table.parse_table(resolve_calls((PRESET_DIR / f"{name}.lua").read_text())))
        entries = {k: v for k, v in entries.items() if k.lower() != "version"}
        got = values[name]
        unknown = [k for k in entries if k not in got]
        for k, v in got.items():
            total += 1
            want = norm(entries[k]) if k in entries else apoc[k]
            have = got[k]
            if k in entries and isinstance(entries[k], str):
                want = entries[k]
            same = want == have
            if not same:
                try:
                    same = float(want) == float(have)
                except ValueError:
                    pass
            if not same:
                diffs += 1
                print(f"DIFF {name} {k}: file {want!r} game {have!r}")
        print(f"{name}: {len(entries)} entries in the file, {len(unknown)} not options {unknown[:5]}, "
              f"{sum(1 for k in got if k in entries)} set by the file, "
              f"{sum(1 for k in got if got[k] != apoc[k])} differ from Apocalypse")
    print(f"{total} values compared, {diffs} differences")
    return 1 if diffs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
