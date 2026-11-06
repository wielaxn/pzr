"""Reader of navigation research results (spec writer helper, our own code): the JSON lines of tests/oracle/zombies/navq.py -> rows.
Shared by the navigation checkers and analysis scripts. Standard library only."""
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
RESULTS = ROOT / ".local" / "nav" / "results"


def load(name):
    """Query rows of a result file (a dict per query with nodes as a list of (x, y, z, flags))."""
    rows = []
    for line in (RESULTS / f"{name}.jsonl").read_text().splitlines():
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("kind") == "query":
            r["nodes"] = [tuple(n) for n in r["nodes"]]
            rows.append(r)
    return rows


def polyline_length(nodes):
    return sum(math.dist(a[:2], b[:2]) for a, b in zip(nodes, nodes[1:]))


def flagged(nodes):
    """The nodes that carry a flag (the route crosses something there)."""
    return [n for n in nodes if n[3]]
