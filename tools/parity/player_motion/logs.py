"""Reads a position log of either side into the same per-update records the metrics work on.

A record (dict): su (script update, 0 = first update after the settle), x, y, facing and body (radians, east 0, south a quarter turn), speed
(squares a second, from the places, the same way for both sides), gait (walk, run, sprint or None), node (the base layer's dominant node:
the one with the most track weight), nodes (all live node names of the base layer), turn_nodes (live nodes of the other layers), tracks
({clip: weight} summed over layers), root (side, forward) when the side has it.

Our log numbers its updates from 1 from the start of the run, so su = n - 1 - settle (settle read from the script). The stock's lines carry su.
Python 3.11+, standard library only."""
import json
import math
from pathlib import Path

UPDATES_PER_SECOND = 60.0


def read_lines(path):
    lines = []
    for text in Path(path).read_text().splitlines():
        try:
            lines.append(json.loads(text))
        except json.JSONDecodeError:
            continue          # a killed run cuts its last line
    return lines


def is_clean(path):
    """A stock run is clean when no step of it had a hitch of the real frame time (its end line says `hitches`: 0); ours always is."""
    lines = read_lines(path)
    end = next((l for l in reversed(lines) if l.get("kind") == "end"), {})
    return end.get("hitches", 0) == 0 and end.get("complete", True)


def _ours_layers(anim):
    nodes, others, tracks, node, best = [], [], {}, None, -1.0
    for index, layer in enumerate(anim.get("layers") or []):
        for n in layer["nodes"]:
            (nodes if index == 0 else others).append(n["name"])
            if index == 0 and n["weight"] > best:
                node, best = n["name"], n["weight"]
            for t in n["tracks"]:
                tracks[t["clip"]] = tracks.get(t["clip"], 0.0) + n["weight"] * t["share"]
    return node, nodes, others, tracks


def _stock_layers(anim):
    nodes, others, tracks, node, best = [], [], {}, None, -1.0
    for index, layer in enumerate(anim.get("layers") or []):
        weight = sum(w for _, w in layer["tracks"])
        for name in layer["nodes"]:
            (nodes if index == 0 else others).append(name)
        if index == 0 and layer["nodes"]:
            # the dominant node: the node list has no weights, so the last listed node (the newest) unless the tracks say nothing
            node = layer["nodes"][-1]
        for clip, w in layer["tracks"]:
            tracks[clip] = tracks.get(clip, 0.0) + w
    return node, nodes, others, tracks


def load(path, settle=None):
    """-> (header, [records]). settle: the script's settle (needed for our logs, whose numbering starts at the run's first update)."""
    lines = read_lines(path)
    header = next((l for l in lines if l.get("kind") == "header"), {})
    stock = header.get("side") == "stock"
    if settle is None:
        settle = header.get("settle", 0)
    records, previous = [], None
    for line in lines:
        if line.get("kind") != "update":
            continue
        su = line["su"] if stock else line["n"] - 1 - settle
        if su < 0:
            previous = (line["pos"][0], line["pos"][1])
            continue
        x, y = line["pos"][0], line["pos"][1]
        speed = 0.0 if previous is None else math.hypot(x - previous[0], y - previous[1]) * UPDATES_PER_SECOND
        previous = (x, y)
        anim = line.get("anim") or {}
        node, nodes, others, tracks = (_stock_layers if stock else _ours_layers)(anim)
        root = anim.get("root_motion")
        records.append({"su": su, "x": x, "y": y, "facing": line.get("facing"), "body": line.get("body"), "speed": speed,
                        "gait": line.get("gait"), "node": node, "nodes": nodes, "turn_nodes": others, "tracks": tracks,
                        "root": root, "state": anim.get("state"), "keys": line.get("keys", ""),
                        "tf": anim.get("frame_multiplier")})
    return header, records


def angle_difference(a, b):
    """The short-way difference of two angles in radians, in [0, pi]."""
    d = (a - b + math.pi) % (2 * math.pi) - math.pi
    return abs(d)
