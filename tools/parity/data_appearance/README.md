# Harness data_appearance

Harness for the files that decide how a person looks and the random choices made when a character is dressed:
clothing item files and the guid table (with mod prefixes), outfits and their merging, decal groups and files, hair,
beard and voice styles, the sorted style lists, the hair/beard/hair colour draws of an outfit (ledger rows
`data.clothing.outfits.001`, `data.clothing.items.001`, `data.clothing.decals.001`, `data.hair.styles.001`,
`data.voice.styles.001`; specs `spec/data/clothing-outfits.md`, `spec/data/hair-voice.md`).

```
engine:  cargo run -p pz-data-appearance --release --example data_appearance_probe -- appearance   --out {engine_out}/data_appearance.jsonl   (the runner's {engine_out} is .local/engine/new)
         cargo run -p pz-actors --release --example actors_probe -- looks --append   (adds the dressing and hair lines to it)
compare: python3 tools/parity/data_appearance/compare.py [--show N]
check:   python3 tools/parity/data_appearance/compare.py --self-test
runner:  python3 tools/parity.py run data_appearance
robust:  target/release/examples/actors_probe looks --append --seed N   (after the pz-content probe; other draws; the comparisons must pass for any seed)
```

The file readers are `pz-data-appearance` (their probe `data_appearance_probe` sits there too); the draws that dress a character and pick its hair are `pz-actors` (`looks`).
Their probes write one dump, the `pz-data-appearance` probe first and the `pz-actors` probe added with `--append`, in case order.
The first probe command of `scenario.toml` rebuilds the invented mods (`tests/oracle/appearance/build_mods.py`, no game
material) into `.local/scratch/appearance_mods`; the golden runs were made with exactly these mods.

## Cases

`cases.tsv`: `id`, `kind`, the mods (`;` separated, in load order), then the kind's cells (a cell in double quotes is
the text inside, so that an empty or blank outfit name can be written).

| Kind | Cells | Engine line | Compared with |
|---|---|---|---|
| `tables` | golden run id | none (input) | The run that dumped the Lua tables the rules take as input: the body locations in order with the exclusions, `DefaultClothing`, `HairOutfitDefinitions`, the common hair colours (`tests/oracle/appearance/probes/tables.lua`). The engine will get them from the Lua runtime; until then the probe reads the dump |
| `lines` | none | `lines`: the text lines of the oracle's `full_dump` probe | `stock`, `zzapp`, `zzall` of `runs.json`: every line equal and no line extra (sorted outfit, hair, beard and voice lists, every hair, beard and voice style, 1,580 stock clothing assets and the mod ones, decal expansions, the lookups, the hat alternates) |
| `decal_files` | none | one tab separated line per decal file of the install | the files themselves read as data (texture, rectangle, usable) |
| `dress` | outfit, `female` or `male`, count | counts per item type, per property and per worn order | `dress_app` (mod ZzApp) and `dress_all` (four mods) of `runs.json`; the rules of the spec at 5 sigma; the golden counts at 5 sigma (two-sample) |
| `hair` | outfit, count | valid styles of both sexes and histograms of the hair (both sexes) and beard draws | run `hair`; the spec's rates at 6 sigma; golden histograms at 6 sigma |
| `colour` | outfit, count | histogram of the hair colour of a man dressed in the outfit | run `hair`; 40 percent forced colour and 20 equal common colours at 6 sigma |

Engine lines are JSON objects with `case`, `kind` and the fields of the kind; a case the probe could not run has
`probe_error`.

## What is exact and what is statistical

The lines, the lists and every lookup are exact (equal text). Dressing and the hair draws are statistical: the
engine uses its own generator (`WorldRng`), so the draw order is not compared. Deterministic invariants are checked
exactly on the engine's numbers: worn order, location replacement, exclusion, spawn-with, empty results for unknown or
wrong-sex outfits, the support of a histogram, probabilities of 0 and 1. Rates use 5 sigma (6 for hair, as the spec's
checker did) with a floor of 1.5 draws.

## Weaknesses

- The golden of outfit `ZzO_HairE` colour was uninformative (the outfit does not exist, so the oracle's character kept
  its colour); the case is not in `cases.tsv`. The forced colour is covered by `ZzO_Hair`.
- The probe's own model of the valid styles for the empty outfit name in `valid male  ::` applies restrictions that the
  game does not apply to the empty name (spec C3); for that one outfit the golden draws are compared instead.
- The tables come from an oracle dump instead of the Lua runtime; the dump is in the pass cache (`inputs`).
- Hair growth (H10), the random outfit pickers (O13), mask names and shader/attach fields are source only in the specs and
  have no golden here.
