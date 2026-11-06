# Harness data_fluids

Exact-tier harness for the fluid and energy definition scripts (ledger rows `data.fluids.parse.001`,
`data.energy.parse.001`; spec `spec/data/fluids.md`).

```
oracle:  python3 tools/oracle/run.py --scenario fluids_dump      (twice; the two runs must be identical)
engine:  cargo run -p pz-data-items --release --example data_items_probe -- fluids [--mod ID=MOD_FOLDER ...]   (writes .local/engine/fluids_dump.jsonl)
compare: python3 tools/parity/data_fluids/compare.py [--show N] [--json OUT]
check:   python3 tools/parity/data_fluids/compare.py --self-test
runner:  python3 tools/parity.py run data_fluids
```

Golden runs: `.local/golden/fluids_dump/20261103T132507Z-3a2afb` and `20261103T132528Z-4e5285` (identical; 61 fluid
definitions, 61 fluid objects, 7 energy definitions).

## Engine output format

JSON lines, UTF-8, order free, other lines ignored:

```
{"kind":"fluid_script"|"fluid"|"energy_script","name":"<block name>","order":<n>,"props":{"<getter>":<value>,...}}
```

A line is keyed by `kind` and `name`; `order` (position in the game's list, spec F11) and `bodies` (script lines)
are informative and not compared. Values use the encodings of `tools/parity/data_recipes/README.md` (references
`o:Fluid:<name>`, `o:Script:<module>.<name>`; nested objects one or two levels; fixed object texts with `@ADDR` copied
from the golden). The comparison code is that of `data_recipes` (imported), so tolerances and deferral options are
the same: none and none.

## Known weaknesses

- The golden is the stock scripts only; mod cases (merging, removals, colour keys, modded types) are checked against
  the E18 explore run (`tests/oracle/fluids/`).
- Colour names are measured only for the 33 names stock fluids use (`spec/data/fluid-colors.tsv`).
