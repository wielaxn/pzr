#!/usr/bin/env python3
"""Prepares the credits list that the client's credits screen reads at run time.

    python3 tools/gen_credits/gen_credits.py [--run DIR] [--out FILE]
    python3 tools/gen_credits/gen_credits.py --self-test

The groups, roles and names of the credits screen are not in a data file of the install (the game holds them in its own code), so they are read from
what the stock client answered: the row `data` of the probe `tests/oracle/ui/probes/D_credits_scroll.lua` (run it with `tools/oracle/ui_oracle.py
--label credits`), by default the newest run `.local/ui/credits-*`. The output is `.local/credits/credits.tsv` (gitignored with the rest of `.local/`;
the crate builds and passes its tests without it, and a missing file gives an empty credits list):

    group <TAB> title key <TAB> logo picture path (empty for none) <TAB> ordinal among the group constants
    role  <TAB> title key <TAB> ordinal among the role constants
    name  <TAB> name

a role belongs to the group above it and a name to the role above it. Python 3.11+, standard library only.
"""
import argparse
import json
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RUN_GLOB = "credits-*"
RUN_FILE = "mod_output.jsonl"
DEFAULT_OUT = ROOT / ".local" / "credits" / "credits.tsv"
DATA_TAG = "data"
NO_LOGO = "nil"


def newest_run():
    runs = sorted((ROOT / ".local" / "ui").glob(RUN_GLOB))
    if not runs:
        sys.exit("no run of the credits probe under .local/ui (run tools/oracle/ui_oracle.py --label credits --script tests/oracle/ui/probes/D_credits_scroll.lua)")
    return runs[-1]


def data_row(run):
    for line in (run / RUN_FILE).read_text(encoding="utf-8").splitlines():
        row = json.loads(line)
        if row.get("kind") == "probe" and row.get("tag") == DATA_TAG:
            return row["d"]
    sys.exit(f"{run / RUN_FILE} has no '{DATA_TAG}' row")


def tsv_lines(data):
    lines = []
    for group in data["groups"]:
        logo = "" if group["logo"] == NO_LOGO else group["logo"]
        lines.append(f"group\t{group['title']}\t{logo}\t{group['ordinal']}")
        for role in group["roles"]:
            lines.append(f"role\t{role['title']}\t{role['ordinal']}")
            lines.extend(f"name\t{name}" for name in role["names"])
    return lines


def write(run, out):
    lines = tsv_lines(data_row(run))
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{out}: {len(lines)} lines from {run.name}")


def self_test():
    data = {"groups": [{"title": "g.one", "logo": NO_LOGO, "ordinal": 0, "roles": [{"title": "r.a", "ordinal": 3, "names": ["Ada", "Bo"]}]},
                       {"title": "g.two", "logo": "media/x.png", "ordinal": 1, "roles": [{"title": "r.b", "ordinal": 2, "names": ["Cy"]}]}]}
    assert tsv_lines(data) == ["group\tg.one\t\t0", "role\tr.a\t3", "name\tAda", "name\tBo", "group\tg.two\tmedia/x.png\t1", "role\tr.b\t2", "name\tCy"]
    with tempfile.TemporaryDirectory() as folder:
        run = Path(folder)
        (run / RUN_FILE).write_text(json.dumps({"kind": "probe", "tag": DATA_TAG, "d": data}) + "\n", encoding="utf-8")
        assert data_row(run) == data
    print("self-test passed")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--run", type=Path, help="a run folder of the credits probe (default: the newest under .local/ui)")
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return
    write(args.run or newest_run(), args.out)


if __name__ == "__main__":
    main()
