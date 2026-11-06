#!/usr/bin/env python3
"""Reads the physics numbers of every vehicle script of the oracle install (class A data) into .local/golden/physics/script_params.tsv (gitignored)
and prints their ranges. A key a script does not name is left empty (a template or the default supplies it). Usage: script_params.py"""
import re, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
INSTALL = Path(tomllib.loads((ROOT / ".local" / "config.toml").read_text())["install"]["oracle"])
KEYS = ["mass", "engineForce", "maxSpeed", "maxSpeedReverse", "steeringClamp", "steeringIncrement", "wheelFriction", "suspensionStiffness",
        "suspensionDamping", "suspensionCompression", "suspensionRestLength", "rollInfluence", "stoppingMovementForce", "offroadEfficiency",
        "gearRatioCount", "extents", "centerOfMassOffset", "engineQuality"]
BLOCK = re.compile(r"^\s*(template\s+)?vehicle\s+(\S+)\s*\{", re.M)


def blocks(text):
    """(name, is_template, body at depth 1 only) of each vehicle block; nested blocks are cut out."""
    for m in BLOCK.finditer(text):
        depth, i, top = 1, m.end(), []
        while i < len(text) and depth:
            c = text[i]
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
            elif depth == 1:
                top.append(c)
            i += 1
        yield m.group(2), bool(m.group(1)), "".join(top)


def main():
    out = ROOT / ".local" / "golden" / "physics"
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    for f in sorted((INSTALL / "media" / "scripts").rglob("*.txt")):
        text = f.read_text(errors="replace")
        if "vehicle" not in text:
            continue
        for name, is_tpl, body in blocks(text):
            kv = dict(re.findall(r"^\s*(\w+)\s*=\s*([^,\n]*),?", body, re.M))
            rows.append([name, "template" if is_tpl else "vehicle"] + [kv.get(k, "").strip() for k in KEYS])
    with open(out / "script_params.tsv", "w") as fh:
        fh.write("\t".join(["name", "kind"] + KEYS) + "\n")
        for r in rows:
            fh.write("\t".join(r) + "\n")
    veh = [r for r in rows if r[1] == "vehicle"]
    print(len(veh), "vehicle blocks", len(rows) - len(veh), "template blocks")
    for i, k in enumerate(KEYS):
        vals = sorted(float(r[2 + i]) for r in veh if re.fullmatch(r"-?[\d.]+", r[2 + i]))
        if vals:
            print(f"{k:22s} named in {len(vals):3d} scripts  min {vals[0]:8.2f}  median {vals[len(vals)//2]:8.2f}  max {vals[-1]:8.2f}")


main()
