#!/usr/bin/env python3
"""Find out which item script keys are integer-typed, float-typed or neither, using the oracle's own error log.

    python3 tools/oracle/probe_item_key_types.py make OUT.txt          # writes a probe script (module KT)
    ... run it as a scratch mod with the oracle (see tests/oracle/item_scripts/README.md, experiment E11) ...
    python3 tools/oracle/probe_item_key_types.py read SERVER.log [--out spec/data/item-key-kinds.tsv]

`make` writes, for every key the install's item scripts use, three items that set the key to `5.5`, `abc` and
`true`. The game removes an item whose value cannot be converted and logs its name, so `read` needs only the server
log (a probe run may even end in a world-load failure after the scripts were read). Kinds: `integer` (all three
rejected), `float` (`abc` and `true` rejected, `5.5` accepted), `other` (none rejected: text, flag, list, name).
Python 3.11+, standard library only.
"""
import argparse
import re
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pzscript  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
PROBE_VALUES = (("frac", "5.5"), ("word", "abc"), ("bool", "true"))


def probe_keys():
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    defs = pzscript.item_definitions(Path(cfg["install"]["oracle"]) / "media" / "scripts")
    return sorted({k.lower() for blocks in defs.values() for b in blocks for k, _ in b.entries})


def make(out):
    keys = probe_keys()
    lines = ["module KT", "{"]
    for i, key in enumerate(keys):
        for tag, value in PROBE_VALUES:
            lines += [f"    item K{i:03d}_{tag}", "    {", f"        {key} = {value},", "    }"]
    lines.append("}")
    Path(out).write_text("\n".join(lines) + "\n")
    print(f"{len(keys)} keys, {len(keys) * len(PROBE_VALUES)} items -> {out}")


def read(log, out):
    keys = probe_keys()
    text = Path(log).read_text(errors="replace")
    removed = set(re.findall(r"removing script due to load error = (K\d+_\w+)", text))
    rows = []
    for i, key in enumerate(keys):
        got = {tag for tag, _ in PROBE_VALUES if f"K{i:03d}_{tag}" in removed}
        if got == {"frac", "word", "bool"}:
            kind = "integer"
        elif got == {"word", "bool"}:
            kind = "float"
        elif not got:
            kind = "other"
        else:
            kind = "mixed:" + "+".join(sorted(got))
        rows.append((key, kind))
    Path(out).parent.mkdir(parents=True, exist_ok=True)
    Path(out).write_text("key\tkind\n" + "".join(f"{k}\t{v}\n" for k, v in rows))
    counts = {}
    for _, v in rows:
        counts[v] = counts.get(v, 0) + 1
    print(f"{len(rows)} keys -> {out}: {counts}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    m = sub.add_parser("make")
    m.add_argument("out")
    r = sub.add_parser("read")
    r.add_argument("log")
    r.add_argument("--out", default=str(ROOT / "spec" / "data" / "item-key-kinds.tsv"))
    args = ap.parse_args()
    make(args.out) if args.cmd == "make" else read(args.log, args.out)


if __name__ == "__main__":
    main()
