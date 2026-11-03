# Simulation parity: how many cases and how they are checked

Owner decision, 2026-11-03: everything under `pz-sim` and the domain crates it drives must be spot on, not only the
renderer. PZ is more random than most games, so the bar is a large case catalogue, at least 1,000 cases and probably
several thousand, run against the oracle. Bugs follow the [parity policy](../design/parity-policy.md): keep what
players or mods rely on, fix the rest behind one switch each ([fixes](fixes.md)).

## What "spot on" means for random behaviour

- **Exact where it is a rule:** given the same state and inputs, formulas, state machines, limits, thresholds and
  ordering must match exactly. Rules that look random but take their random value from a stated range are exact once
  the value is fixed (check bounds, and check every outcome the oracle can produce is produced by ours).
- **Distribution where it rolls dice:** N runs per side, tests at 5 sigma (the same as the dressing and radio
  harnesses), with N chosen so a one-percent shift in a probability is detected. The draw order is never matched
  ([workflow](workflow.md)).
- **To confirm with the oracle:** whether a scenario can pin the random seed or force a roll (a Lua call on the
  server). If it can, exact comparison covers more rules; the first spec writer for sim checks this and records it.

## Case catalogue (targets, by area; a case is one scenario with one measured outcome set)

| Area | Examples | Target cases |
|---|---|---|
| Combat | hit chance, damage per weapon and skill, criticals, knockdown, stagger, fall, shove, stomp, firearms (aim, recoil, jam), bleeding | 200 |
| Zombie behaviour | hearing and sight ranges by state and light, noise propagation, targeting, lunge, attack, wander, crawlers, sprinter and speed settings, door and window attacks, climbing | 250 |
| Population | spawn per chunk, density by zone, respawn and migration, outfits on spawn, horde events, helicopter | 120 |
| Player body | stats (hunger, thirst, fatigue, boredom, stress), moodles, temperature and clothing, wounds, infection, healing, sickness, traits | 200 |
| Skills and XP | gain per action, multipliers, level effects, recipes unlocked | 80 |
| Items and containers | weight, condition and wear, spoilage and cooking, fluid transfer, stacking, drop and pickup | 150 |
| Crafting and timed actions | durations, results, failures, tool wear, evolved recipes, fixing | 150 |
| Farming, foraging, fishing, trapping | growth stages, yields, weather effects, search chances | 100 |
| Vehicles | engine and fuel, damage by collision, parts and repair, physics at fixed inputs, theft and keys | 120 |
| Animals | needs, breeding, production, behaviour | 60 |
| World systems | time and seasons, weather and climate, lighting values, fire spread, electricity and generators, water | 150 |
| Navigation | path results, door and window rules, climbing and crawling through | 80 |
| Sandbox options | each option's effect, presets | 100 |
| **Total** | | **about 1,760** |

Cases are written as data (scenario files), not as one Rust test each, so adding a case costs a few lines.

## How the catalogue grows without writing 1,760 by hand

- **Scenario generator:** random scenarios from a seeded generator (state, items, skills, weather, positions), the same
  scenario run on the oracle and on our engine, outputs compared by the case's tier. Failures are minimised and saved as
  fixed cases. The generator is what makes thousands of comparisons cheap.
- **Per-rule spec cases:** each sim spec lists its rules, and each rule has at least one case that would fail if the rule
  were wrong, plus a boundary case (limits, zero, negative, empty).
- **Quirk cases:** every bug or odd behaviour found becomes a case first, faithful setting, then a documented fix case
  if we offer a fix.
- **Mod interaction cases:** the common wrapper patterns for Lua hooks in the sim (step 6.4 data).

## Order

Cases are written when the area's spec is written, never later in bulk. Start with the rule-based areas (items,
containers, crafting, body stats, skills), which are mostly exact and need no live zombie, then climate and time,
then combat and zombies, then population and vehicles. Each area's first spec writer also records the oracle's
limits for that area (what the dedicated server can and cannot observe).

## Cost control

One area per spec-writer run, with at most the agent count the owner allows ([usage](../plans/roadmap.md)). The
generator and the harness runner are shared tools, built once.
