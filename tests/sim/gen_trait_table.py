#!/usr/bin/env python3
"""Writes spec/data/traits-professions.tsv: the 97 traits and 25 professions (cost, exclusions, granted traits, boosts, measured engine effect).
Source: golden scripts_dump (class B) for the data columns; the effect column is from the measurements of spec/sim/skills-traits.md
and spec/sim/body-skills.md. Run: python3 tests/sim/gen_trait_table.py"""
import glob, json
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]
EFFECT = {   # trait type -> (measured engine effect, rule)
    "base:heartyappetite": ("hunger rate x1.5", "body-skills B1"), "base:lighteater": ("hunger rate x0.75", "body-skills B1"),
    "base:highthirst": ("thirst rate x2", "body-skills B2"), "base:lowthirst": ("thirst rate x0.5", "body-skills B2"),
    "base:needsmoresleep": ("fatigue rate x1.3", "body-skills B3"), "base:needslesssleep": ("fatigue rate x0.7", "body-skills B3"),
    "base:fastlearner": ("experience boost x1.3 (not Fitness, Strength)", "body-skills X2"), "base:slowlearner": ("experience boost x0.7 (not Sprinting, Fitness, Strength)", "body-skills X2"),
    "base:pacifist": ("experience boost x0.75 on Axe, Blunt, Small Blunt, Long Blade, Small Blade, Spear, Aiming", "body-skills X2"),
    "base:crafty": ("experience boost x1.3 on the Crafting skills", "body-skills X2"),
    "base:keenhearing": ("hearing range +3 (3.5 to 6.5)", "skills-traits T1"), "base:hardofhearing": ("hearing range 2.5, hear-distance modifier 4.5", "skills-traits T1"),
    "base:deaf": ("hearing range 2 (wins over hard of hearing)", "skills-traits T1"),
    "base:obese": ("recovery modifier x0.4; climbing points -12.5", "skills-traits T2, T5"), "base:overweight": ("recovery modifier x0.7; climbing points -7.5", "skills-traits T2, T5"),
    "base:very underweight": ("recovery modifier x0.7, damage dealt x0.6", "skills-traits T2"), "base:underweight": ("damage dealt x0.8", "skills-traits T2"),
    "base:emaciated": ("recovery modifier x0.3, damage dealt x0.4", "skills-traits T2"),
    "base:outdoorsman": ("weather penalty modifier 1 instead of 1.5", "skills-traits T3"), "base:asthmatic": ("endurance loss modifier 1.2", "skills-traits T3"),
    "base:axeman": ("tree chopping speed figure 1 instead of 0.8", "skills-traits T4"), "base:inventive": ("inventive test true", "skills-traits T4"),
    "base:inventive_prof": ("inventive test true", "skills-traits T4"), "base:allthumbs": ("awkward hands test true; climbing points -2", "skills-traits T4, T5"),
    "base:gymnast": ("climbing points +2 (once)", "skills-traits T5"), "base:dextrous": ("climbing points +2 (once)", "skills-traits T5"), "base:burglar": ("climbing points +2 (once)", "skills-traits T5"),
    "base:organized": ("container capacity x1.3 (at least +1)", "skills-traits T6"), "base:disorganized": ("container capacity x0.7 (at least 1)", "skills-traits T6"),
    "base:claustrophobic": ("panic +1.229464 per update indoors at raw multiplier 4.5, no boredom growth", "skills-traits T8"), "base:agoraphobic": ("panic +1.2375 per update outdoors at raw multiplier 4.5", "skills-traits T8"),
    "base:fasthealer": ("new scratch healing time 4..10 (7..15 without the trait), cut 5..10 (10..20), pain and bleeding in proportion", "skills-traits T9"),
    "base:slowhealer": ("new scratch healing time 15..25, cut 20..30, pain and bleeding in proportion", "skills-traits T9"),
    "base:smoker": ("nicotine withdrawal reaches 0.5 after 500 game minutes; Stress moodle level 1", "skills-traits T8"),
    "base:weightgain": ("weight state increasing (+3.9e-6 per update)", "skills-traits T8"),
}


def main():
    run = sorted(glob.glob(str(ROOT / ".local" / "golden" / "scripts_dump" / "2026*")))[-1]
    rows = [json.loads(l) for l in open(run + "/snapshots.jsonl")]
    out = ["# Traits and professions as the stock game defines them (cost as the definition holds it; the direction in which a cost spends creation points is open, QUESTIONS sim.traits.points.001) with the measured engine effect.",
           "# Source: golden scripts_dump runs (class B) and spec/sim/skills-traits.md; regenerate with tests/sim/gen_trait_table.py.",
           "kind\ttype\tcost\texcludes\tgranted_traits\tboosts\tengine_effect\trule"]
    for kind in ("trait", "profession"):
        for x in sorted((r for r in rows if r.get("kind") == kind), key=lambda r: r["name"]):
            p = x["props"]
            cost = p["getCost"][2:]
            excl = ";".join(o[2:] for o in p.get("getMutuallyExclusiveTraits", []))
            granted = ";".join(o[2:] for o in p.get("getGrantedTraits", []))
            boosts = ";".join(x["extra"].get("xpBoosts", []))
            eff, rule = EFFECT.get(x["name"], ("", ""))
            if kind == "trait" and boosts and not eff:
                eff, rule = "creation: boosts become starting levels (Fitness and Strength relative to 5)", "skills-traits C2"
            elif kind == "trait" and boosts:
                eff += "; creation boosts as levels"; rule += ", C2"
            out.append("\t".join([kind, x["name"], cost, excl, granted, boosts, eff, rule]))
    (ROOT / "spec" / "data" / "traits-professions.tsv").write_text("\n".join(out) + "\n")
    print(len(out) - 3, "rows")


main()
