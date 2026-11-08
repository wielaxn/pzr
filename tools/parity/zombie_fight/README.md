# Harness zombie_fight

The zombie fight of the Rust zombie plugin (lunge, attack, stagger, knock-down, eating, wounds, thumps; `docs/design/ecs.md` section 42, deviation rows D040 to D044)
against the stock game's measurements (`spec/sim/zombie-behaviour.md`, "Fight measurements", F1 to F8). Statistical tier for lengths and distances, exact for damage numbers.

## The golden

Two kinds of run, named in `.local/golden/fight/runs.json` (gitignored; the golden stays under `.local/`):

- **Server runs** (`tests/oracle/zombies/thump_strength.lua` through `zrun.py lua --debug`): the damage one reported thump does to a door, a gate, a window, a thumpable wall
  piece, a door or window with four planks and a door with a metal sheet, by the thumper's strength 1 to 5, the number of thumpers 1 to 3 and the Strength option at the time of the
  thump. `lines.jsonl` of each run has one line per thump.
- **Client runs** (`tools/oracle/client_motion.py` with `tests/oracle/motion/fight_field.lua`, `fight_chase.lua`, `fight_stagger.lua`, `fight_doors_wounds.lua`): one row per client update.
  `python3 tests/oracle/motion/fight_report.py RUN_DIR... --out .local/golden/fight/summary.json` makes the summary the compare script reads.

## Run

```
python3 tools/parity.py run zombie_fight                  # the probe and the engine rows
python3 tools/parity/zombie_fight/compare.py --show 20    # every check with its detail
python3 tools/parity/zombie_fight/compare.py --prepare    # writes {engine_out}/zombie_fight/scenarios.jsonl for the probe
```

## Engine side

The probe is the example `fight_probe` of `pz-zombies` (`crates/plugins/simulation/zombies/examples/fight_probe/`). `compare.py --prepare` writes
`{engine_out}/zombie_fight/scenarios.jsonl` from the golden summary (48 chase trials, 300 knock-downs per speed option, the stagger sets, the server's thump series, the
eaters, one wound scene) and the probe replays them through `ZombieFightPlugin`, writing `rows.jsonl`, lines of `pzr-fight-rows/1`:

```json
{"format":"pzr-fight-rows/1","case":"chase","id":"appr_k2_d3_r1","speed_option":2,"start":4.5,"lunge_start":3.4,"attack_start":0.68,"lunge_end":0.68}
{"format":"pzr-fight-rows/1","case":"lying","option":2,"seconds":2.3,"fall_s":1.167,"get_up_s":2.4}
{"format":"pzr-fight-rows/1","case":"stagger","set":"bat_s5","weapon_mod":0.5,"seconds":0.683}
{"format":"pzr-fight-rows/1","case":"thump_damage","target":"door","strength":3,"option":2,"thumpers":2,"start":500,"health_after":[497,494,491,488,485,482],"behind_after":[500,500,500,500,500,500]}
{"format":"pzr-fight-rows/1","case":"thump_rate","kind":"crawler","object":"window","reports":12,"noises":0}
{"format":"pzr-fight-rows/1","case":"eat","id":9,"from_body":0.454,"to_body":0.206,"creep":0.248,"cos_to_body":1.0,"seconds":40.0}
{"format":"pzr-fight-rows/1","case":"wound","part":"Hand_L","wound":"cut","bleeding_time":2.6,"infected":false}
```

The compare script (section E) holds the rows to the golden with explicit tolerances: damage series exactly (the start health too), the attack and lunge distances by the
oracle's extremes widened by a step, the lying times by a two-sample Kolmogorov-Smirnov test at 5 sigma (scaled statistic 2.75), the fall and getting up to one frame, stagger lengths to
0.02 s, eating to 0.02 squares, wound bleeding times to the range seen on the part, the wound mix by chi-square at 5 sigma. A quantity the engine does not reproduce is a failing row and no bound was
loosened: the stagger lengths other than 0.683 s (rule unknown, D040), the gate's start health (the world gives a gate 500, D042), the thump pace of every kind but the crawler (thumps are the
client's reports, D042), the eater that began 0.49 squares from the body, and the bleeding of parts the oracle never read back (D041). Without engine rows the compare script checks the oracle side only ("engine rows pending").

## What it can close

Ledger rows `sim.zombies.states.002`, `sim.zombies.attack.002`, `sim.zombies.thump.002`, `sim.zombies.toughness.002` (their numbers; status stays what the implementer set) and the oracle
column of deviations D040 to D044.

## Tracked gaps

`compare.py` holds a `KNOWN_GAPS` list: 26 engine rows that differ from the oracle today (stagger lengths and the eater's creep, D040; bleeding on parts the oracle never read back, D041; the gate's health and the thump paces, D042 in `docs/parity/deviations.md`). They are printed as `known gap D0xx ...` and do not fail the harness. Any other failing row fails it, no tolerance is loosened, and a listed row that starts to hold is reported ("remove it from KNOWN_GAPS").
