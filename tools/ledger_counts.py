#!/usr/bin/env python3
"""Count behaviour-ledger rows by status per area file (spec/ledger/*.tsv).

    ledger_counts.py            print the markdown table
    ledger_counts.py --write    rewrite the README's marked blocks (badge text and table) from the ledger
    ledger_counts.py --check    exit 1 when the README blocks are out of date or a row has a status word the ledger does not define

Status words: `verified` (our code against the stock), `spec-verified` (the stock against our spec model; no engine code does it, not built),
`implemented`, `partial`, `specified`, `source-only`, `unspecified`, `open`, `waived` (docs/parity/ledger.md).

Percentages are shares of the ledger's own rows (owner, 2026-11-17), not a share of the whole game. The headline is a damped, weighted
score over the README groups (GROUP_WEIGHTS, SATURATION; owner, 2026-11-17); the full per-area table stays unweighted, every row equal.
The README blocks sit between `<!-- ledger-tldr:start -->` / `<!-- ledger-tldr:end -->` (the weighted short table by group),
`<!-- ledger-flat:start -->` / `<!-- ledger-flat:end -->` (the flat table by group, in the nerds section), `<!-- ledger-table:start -->` / `<!-- ledger-table:end -->` (every area) and `<!-- ledger-badge:start -->` / `<!-- ledger-badge:end -->`, and the harness count (`<!-- harness-count:start -->` / `<!-- harness-count:end -->`, one per `tools/parity/<name>/scenario.toml`, the harnesses the parity runner knows).
"""
import csv
import glob
import os
import re
import sys
from collections import Counter

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
README = os.path.join(ROOT, "README.md")
COLUMNS = ["verified", "spec-verified", "implemented", "partial", "specified", "source-only", "unspecified", "open"]


def counts():
    """Rows by status, grouped by each row's `area` column (the files are by theme, so one file holds several areas)."""
    per_area = {}
    for path in sorted(glob.glob(os.path.join(ROOT, "spec", "ledger", "*.tsv"))):
        with open(path, newline="") as handle:
            for row in csv.DictReader(handle, delimiter="\t"):
                area = (row.get("area") or "").strip() or "other"
                per_area.setdefault(area, Counter())[(row.get("status") or "").strip()] += 1
    return per_area


NAMES = {
    "ui": "Menus and UI", "net": "Network protocol", "render": "Rendering", "characters": "Characters (general)",
    "gameplay": "Gameplay rules", "player": "Player and movement", "mp": "Multiplayer", "anim": "Animation",
    "unit_tests": "Stock unit tests", "data": "Game data files", "map": "Map files", "world": "World and chunks",
    "audio": "Audio", "replication": "Replication", "save": "Saves", "inventory": "Inventory", "vehicles": "Vehicles",
    "lua-api": "Lua API", "items": "Items", "lua-vm": "Lua VM", "weather": "Weather", "chat": "Chat", "persistence": "Persistence",
    "start": "Game start", "pvp": "PvP", "mods": "Mods", "zombies": "Zombies", "pathfinding": "Path finding", "factions": "Factions",
    "animals": "Animals", "world-objects": "World objects", "population": "Population", "time": "Time", "noise": "Noise and hearing",
    "physics": "Physics", "misc": "Other", "climate": "Climate", "sim": "Simulation tooling", "crafting": "Crafting", "lua": "Lua",
    "sandbox": "Sandbox options", "traits": "Traits and professions", "loot": "Loot", "fire": "Fire", "fluids": "Fluids",
    "power": "Power and generators", "skills": "Skills", "clothing": "Clothing", "stories": "Random stories", "combat": "Combat",
    "body": "Body and injuries", "movement": "Movement rules", "farming": "Farming", "weapons": "Weapons",
}
BUILT = ("verified", "implemented", "partial")  # `spec-verified` is not built: the stock was compared with our spec model, no engine code does it


def unknown_statuses(per_area):
    """Status words in the ledger that are not defined in docs/parity/ledger.md, with their row counts (the lint of --check)."""
    unknown = Counter()
    for found in per_area.values():
        for status, rows in found.items():
            if status not in COLUMNS and status != "waived":
                unknown[status or "(empty)"] += rows
    return unknown


def percent(part, whole):
    return f"{100 * part / whole:.0f}%" if whole else "-"


def bar(part, whole, width=10):
    filled = round(width * part / whole) if whole else 0
    return "\u2588" * filled + "\u2591" * (width - filled)


def both(part, whole):
    return f"{part} ({percent(part, whole)})"


def table(per_area):
    """One row per area: rows, then verified (our code against the stock), spec-verified (our spec model against the stock, no engine code),
    built (verified, implemented, partial) and not built (spec-verified counts here), each as count and share, and a bar."""
    total = Counter()
    lines = [
        "| Area | Rows | Verified | Spec-verified (not built) | Built (incl. verified) | Not built yet | Verified bar |",
        "| --- | ---: | ---: | ---: | ---: | ---: | --- |",
    ]

    def line(name, found):
        rows, verified, built = sum(found.values()), found["verified"], sum(found[c] for c in BUILT)
        spec_only = found["spec-verified"]
        cells = [name, str(rows), both(verified, rows), both(spec_only, rows), both(built, rows), both(rows - built, rows), bar(verified, rows)]
        return "| " + " | ".join(cells) + " |"

    for area, found in sorted(per_area.items(), key=lambda item: (-sum(item[1].values()), item[0])):
        total.update(found)
        lines.append(line(NAMES.get(area, area), found))
    lines.append(line("All areas", total))
    return "\n".join(lines), total


GROUPS = [
    ("Menus and UI", ["ui"]),
    ("Rendering and look", ["render", "lighting", "camera", "cutout", "treefade"]),
    ("Characters and animation", ["characters", "player", "anim", "body", "movement", "skills", "traits", "clothing"]),
    ("World, weather and map", ["map", "world", "world-objects", "weather", "climate", "time", "fire", "power", "fluids", "farming", "loot", "stories", "noise", "physics"]),
    ("Items, inventory and crafting", ["items", "inventory", "crafting"]),
    ("Combat and weapons", ["combat", "weapons", "pvp"]),
    ("Zombies, animals and vehicles", ["zombies", "animals", "vehicles", "pathfinding", "population"]),
    ("Multiplayer and network", ["net", "mp", "replication", "chat", "factions", "persistence"]),
    ("Lua, mods and tests", ["lua", "lua-api", "lua-vm", "mods", "unit_tests", "sim"]),
    ("Game data, saves and start", ["data", "save", "start", "sandbox"]),
    ("Audio", ["audio"]),
]


# The owner's weights for the headline score (2026-11-17): how much of "the game" each README group is worth. Hand-set; edit this one dict
# to change them. A group missing here (the "Other" rows) weighs nothing; Audio is 0 until sound is a pass of its own.
GROUP_WEIGHTS = {
    "Menus and UI": 10,
    "Rendering and look": 10,
    "Characters and animation": 15,
    "World, weather and map": 15,
    "Items, inventory and crafting": 12,
    "Combat and weapons": 12,
    "Zombies, animals and vehicles": 14,
    "Multiplayer and network": 6,
    "Lua, mods and tests": 2,
    "Game data, saves and start": 4,
    "Audio": 0,
}
# A group counts as complete once this share of its rows is built: the rest are edge cases.
SATURATION = 0.8


def by_group(per_area):
    """Row counts by status for each README group (areas with no group are collected under "Other")."""
    grouped = {name: Counter() for name, _ in GROUPS}
    members = {area: name for name, areas in GROUPS for area in areas}
    grouped["Other"] = Counter()
    for area, found in per_area.items():
        grouped[members.get(area, "Other")].update(found)
    return grouped


def built_rows(found):
    return sum(found[status] for status in BUILT)


def group_fill(found):
    """How complete a group counts: built rows over the saturation share of its rows, capped at 1 (an empty group counts 0)."""
    rows = sum(found.values())
    if not rows:
        return 0.0
    return min(1.0, built_rows(found) / (SATURATION * rows))


def score(grouped, weights=None):
    """The headline, 0 to 100: sum of weight x group_fill over the weighted groups, divided by the sum of the weights."""
    weights = GROUP_WEIGHTS if weights is None else weights
    total_weight = sum(weights.values())
    if not total_weight:
        return 0.0
    earned = sum(weight * group_fill(grouped.get(name, Counter())) for name, weight in weights.items())
    return 100 * earned / total_weight


def flat_text(per_area):
    """The raw share, every row equal, with the table by group (inside the nerds section)."""
    total = Counter()
    for found in per_area.values():
        total.update(found)
    rows, built = sum(total.values()), built_rows(total)
    return f"Flat share, every row equal, no weights, no cap: {built} of {rows} rows built ({percent(built, rows)}).\n\n{flat_table(per_area)}"


def flat_table(per_area):
    """One row per group of areas: counts and shares, every row equal, and the verified bar."""
    grouped = by_group(per_area)
    lines = [
        "| Part of the game | Rows | Verified | Spec-verified (not built) | Built (incl. verified) | Verified bar |",
        "| --- | ---: | ---: | ---: | ---: | --- |",
    ]
    total = Counter()
    for name, found in sorted(grouped.items(), key=lambda item: -sum(item[1].values())):
        rows = sum(found.values())
        if not rows:
            continue
        total.update(found)
        built = sum(found[c] for c in BUILT)
        lines.append(
            f"| {name} | {rows} | {both(found['verified'], rows)} | {both(found['spec-verified'], rows)} | {both(built, rows)} | {bar(found['verified'], rows)} |"
        )
    rows, built = sum(total.values()), sum(total[c] for c in BUILT)
    lines.append(
        f"| **All** | **{rows}** | **{both(total['verified'], rows)}** | **{both(total['spec-verified'], rows)}** | **{both(built, rows)}** | {bar(total['verified'], rows)} |"
    )
    return "\n".join(lines)


def tldr(per_area):
    """The short table: one row per part of the game with its weight, its built share and how much of the part counts, and the weighted total."""
    grouped = by_group(per_area)
    lines = [
        "| Part of the game | Weight | Built rows | Counts as | |",
        "| --- | ---: | ---: | ---: | --- |",
    ]
    order = sorted(GROUP_WEIGHTS, key=lambda name: -GROUP_WEIGHTS[name])
    for name in order:
        found = grouped.get(name, Counter())
        rows = sum(found.values())
        fill_share = group_fill(found)
        weight = GROUP_WEIGHTS[name]
        shown = f"{fill_share:.0%}" if weight else "not counted"
        lines.append(f"| {name} | {weight} | {both(built_rows(found), rows)} | {shown} | {bar(fill_share, 1)} |")
    headline = score(grouped)
    lines.append(f"| **All (weighted)** | **{sum(GROUP_WEIGHTS.values())}** | | **{headline:.0f}%** | {bar(headline, 100)} |")
    return "\n".join(lines)


def badge(total):
    rows, done = sum(total.values()), total["verified"]
    return (
        f'<a href="#project-status"><img src="https://img.shields.io/badge/ledger%20verified-{percent(done, rows).replace("%", "%25")}-informational" '
        f'alt="Ledger rows verified: {done} of {rows}"></a>'
    )


def harness_count():
    """The harnesses the parity runner runs: one folder with a scenario.toml per harness under tools/parity/."""
    return len(glob.glob(os.path.join(ROOT, "tools", "parity", "*", "scenario.toml")))


def fill(text, name, body, allow_many=False):
    pattern = re.compile(rf"(<!-- {name}:start -->)(.*?)(<!-- {name}:end -->)", re.S)
    if not pattern.search(text):
        sys.exit(f"README.md has no {name} markers")
    return pattern.sub(lambda m: f"{m.group(1)}\n{body}\n{m.group(3)}" if "\n" in body else f"{m.group(1)}{body}{m.group(3)}", text)


def main():
    per_area = counts()
    if "--check" in sys.argv and unknown_statuses(per_area):
        sys.exit(f"spec/ledger has status words that docs/parity/ledger.md does not define: {dict(unknown_statuses(per_area))}")
    body, total = table(per_area)
    if len(sys.argv) == 1:
        print(body)
        return
    with open(README) as handle:
        old = handle.read()
    new = fill(fill(fill(old, "ledger-table", body), "ledger-badge", badge(total)), "ledger-tldr", tldr(per_area))
    new = fill(new, "ledger-flat", flat_text(per_area))
    new = fill(new, "harness-count", str(harness_count()), allow_many=True)
    if "--check" in sys.argv:
        if new != old:
            sys.exit("README.md ledger counts are out of date: run python3 tools/ledger_counts.py --write")
        print("README.md ledger counts are current")
    elif "--write" in sys.argv:
        with open(README, "w") as handle:
            handle.write(new)
        print("README.md updated:", sum(total.values()), "rows,", total["verified"], "verified, score", f"{score(by_group(per_area)):.1f}")


if __name__ == "__main__":
    main()
