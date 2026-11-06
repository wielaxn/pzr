# Harness map_noise

Exact-tier harness for the zombie intensity noise mask (ledger row `data.maps.intensity.noise.001`; spec
`spec/data/map-files.md` Z3 to Z3e). It reads goldens and the install only; it starts no game server.

## What is compared

Experiment E50 (`tests/oracle/maps/z3_intensity_probe.lua`) wrote the stored intensity of all 1024 chunks of all 4065 cells
with `ZombieVoronoiNoise` on, for three seed texts: `pzr` (run `20261104T040314Z-a06f8a`), `z3alpha` (`20261104T040512Z-6cb4d2`)
and `Wq9` (`20261104T040538Z-42d603`). The engine reads the same install's cell headers, takes each chunk's stored value (Z1,
Z2) and applies the mask of the stock layer table for the seed text; it must write the same 4,162,560 values for each seed.
The totals are also checked: 143,061 non-zero stored values, of which 63,461, 65,758 and 65,840 are cut.

```
oracle:    python3 tools/oracle/run.py --scenario explore ... --seed TEXT   (E50; see tests/oracle/maps/README.md)
engine:    cargo run -p pz-world --release --example world_map_probe -- map-noise --seeds pzr,z3alpha,Wq9
compare:   python3 tools/parity/map_noise/compare.py [--engine FILE]
check:     python3 tools/parity/map_noise/compare.py --self-test
reference: python3 tests/oracle/maps/check_z3.py RAW_RUN SEED:RUN ... (tools/oracle/pzmap_noise.py)
runner:    python3 tools/parity.py run map_noise
```

## Engine output format

JSON lines: `{"kind":"cell","seed":"<text>","x":..,"y":..,"intensity":"<2048 hex digits>"}` (chunk index lx + 32 ly, two digits
each, as in harness `map_files`) and `{"kind":"totals","seed":..,"stored_nonzero":..,"cut":..}` per seed.

## Deferrals and tolerances

None.

## Known weaknesses

- Only the stock layer table (two layers) and three Basic Latin seed texts are measured. The keys `points`, `closest`
  `FIRST` and `SECOND`, and the defaults of Z3a are source only; a mod that changes the layer table, non-ASCII seed texts and
  worlds loaded from a save are not measured (spec Z3e).
