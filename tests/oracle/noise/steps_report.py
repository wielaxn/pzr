#!/usr/bin/env python3
"""Footstep noise (steps.lua): per gait, the (radius, volume) pairs of the sounds made at the player's position, sounds per second of movement and per tile,
the gaps between sounds, and the count of sounds made elsewhere. Usage: steps_report.py MOD_OUTPUT.jsonl"""
import sys
import noise_lib as nl

for gait, g in sorted(nl.steps(sys.argv[1]).items()):
    n = sum(g["pairs"].values())
    gaps = sorted(g["gaps"])
    line = (f"{gait}: {g['reps']} runs, {g['secs']:.0f} s moving, {g['tiles']:.0f} tiles; sounds at the player {n} "
            f"(per second {n / g['secs'] if g['secs'] else 0:.2f}, per tile {n / g['tiles'] if g['tiles'] else 0:.2f}); (radius, volume) {dict(g['pairs'])}; sounds elsewhere {g['far']}")
    if len(gaps) > 5:
        line += f"; gaps median {gaps[len(gaps) // 2]:.2f} s, p10 {gaps[len(gaps) // 10]:.2f}, p90 {gaps[9 * len(gaps) // 10]:.2f}"
    print(line)
