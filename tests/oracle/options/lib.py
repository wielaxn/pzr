"""Helpers for the option experiments: read the lines a probe emitted in an explore run."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "explore"


def out_lines(run_id):
    path = GOLDEN / run_id / "snapshots.jsonl"
    lines = []
    for raw in path.read_text().splitlines():
        row = json.loads(raw)
        if row.get("kind") == "out":
            lines.append(row["text"])
    return lines


def sandbox_state(run_id):
    """name -> dict(type, value, default, min, max, as_string, lua_type, lua_value) from a sandbox_dump run."""
    state = {}
    for text in out_lines(run_id):
        f = text.split("\t")
        if f[0] == "S":
            state[f[2]] = dict(index=int(f[1]), type=f[3], table=f[4], short=f[5], value=f[6], default=f[7],
                               min=f[8], max=f[9], num_values=f[10], page=f[11], custom=f[12], name_text=f[13],
                               tooltip=f[14], value_translation=f[15], as_string=f[16], as_lua=f[17])
        elif f[0] == "T" and f[1] in state:
            state[f[1]]["lua_type"], state[f[1]]["lua_value"] = f[2], f[3]
    return state


def server_state(run_id):
    state = {}
    for text in out_lines(run_id):
        f = text.split("\t")
        if f[0] == "S":
            state[f[2]] = dict(index=int(f[1]), type=f[3], value=f[4], default=f[5], min=f[6], max=f[7],
                               num_values=f[8], tooltip=f[9])
    return state
