# Harness vision

Statistical-tier harness for the shared vision crate `pz-vision`: the squares it reports as could-see and can-see against the
game's own flags in the screenshot oracle's square listings (specs `spec/render/vision.md`, `spec/sim/vision.md`; ledger rows
`render.vision.los.line.001`, `.state.001`, `.doors.001`, `.fence.001`, `render.vision.cone.law.001`, `.terms.001`,
`render.vision.levels.air.001`, `sim.vision.server.002`).

```
engine:   cargo run -p pz-vision --release --example vision_probe -- --out {engine_out}/vision/old
          (and --runs vis-g1 | vis-g4 | vis-g8 into {engine_out}/vision/<run>, and --server --runs vis-g4 into server-vis-g4;
           the five commands are in scenario.toml)
compare:  python3 tools/parity/vision/compare.py [--engine DIR]
check:    python3 tools/parity/vision/compare.py --self-test
runner:   python3 tools/parity.py run vision --fresh
```

The probe turns each `vis` listing (29 by 29 squares round the player, with the objects and their states) into a flat world
(`pz-world`'s `FlatWorld`), puts the scene's player in it (position, facing, stats, traits and climate from the scene file, the
light of the player's square and the square ahead from the listing), and writes the squares of the player's level. The compare
script gives them to `tests/oracle/vision/check_vision.py --ours`, family by family:

| Family | Scenes | Gate (could-see / can-see, percent) | Reference model |
|---|---|---|---|
| old36 | the 36 scenes of `cut-g4`, `cut-g5a`, `cut-g5b`, `rend-g3` (`--strict`) | 98.0 / 97.5 | 98.19 / 97.58 |
| doors | `r_vis_doors_near`, `_far` (22 phases) | 97.8 / 97.8 | 97.89 / 97.87 |
| fences | `r_vis_fence` (20 phases) | 99.2 / 99.8 | 99.26 / 99.87 |
| state | `r_vis_state_*`, `r_vis_night_*` (18 scenes; the scene's stats and traits set in the viewer) | 99.4 / 99.8 | 99.41 / 94.70 (default cone) |
| levels | `r_vis_levels_0`, `_2` (the player's own level) | 98.9 / 99.3 | 98.99 / 99.33 |
| diag | `r_vis_diag_s`, `_n`, `_w`, `_c` (81 phases, isolated obstacles) | 96.4 / 98.4 | 96.45 / 98.41 |
| server | `r_vis_srv_a`, `_b`, `_c`: could-see only, the diagonal step tested from one side | at most 27 differing squares of 2,523 | 0 + 26 + 1 |

The game's rule at the edges of shadows is not derived (spec V13, V29: about 3.5 percent of squares around isolated obstacles
differ), so the line rule is the modelled one and the gates are the reference model's numbers, not 100 percent. The state family
checks the cone terms and the cosine law with the scene's tiredness, intoxication, panic and traits: the can-see share is higher
than the reference model's because the model uses the default cone for every scene. Known difference: the tiredness terms of the
near circle (spec V18) do not match the game at tiredness 0.5 and above (`spec/QUESTIONS.md`, `sim.vision.circle.tired.001`); that
is why the state gate is 99.8 and not 100.

The levels family reads the wall bits of `pz-world`'s `SquareFlags`, which since 2026-11-05 decides an edge from the joined tile flags of
all the objects of a square (spec V31), like the reference model: ours reaches the model's 98.99 / 99.33 (it was 98.59 / 99.33 with one wall bit
per object, the difference being the railings and the stair piece on the square of `r_vis_levels_2`).

Blocked (exit 3) when a golden run or the tile dump is missing. The runs and the dump are local goldens, never committed.

Walls of one square (2026-11-05): the oracle side of the edge-combining rule (spec V31) is `python3 tests/oracle/vision/walls_report.py walls-g3` (58 of 58 phases with the stated rule); the measured cases as
flag lists are `tests/oracle/vision/walls_cases.tsv`, read by the unit test `crates/plugins/simulation/world/tests/wall_cases.rs` (all 58 cases, in every rotation of the object order).
