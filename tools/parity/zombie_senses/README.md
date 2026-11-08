# Harness zombie_senses

The Rust zombie rules (`pz-zombies`, run over its headless host) against the stock client's zombies: hearing and the reaction timing
(noise-hearing N3 to N9), sight (client-rates S1 to S8), walking speeds (Z1) and how a zombie follows a route (navigation N16 to N22).

```
python3 tools/parity.py run zombie_senses
python3 tools/parity/zombie_senses/compare.py --prepare     # writes {engine_out}/zombie_senses/scenarios.jsonl from the goldens
cargo run -p pz-zombies --release --example zombie_probe        # runs the scenes, writes rows.jsonl
python3 tools/parity/zombie_senses/compare.py               # holds the rows to the checkers and the spec's numbers
```

The scenes are the oracle's own trials (`.local/golden/noise/react`, `attract`; `.local/golden/motion/sight`, `sight2`) plus scenes from the
spec's tables. The comparison imports `tests/oracle/sim/check_noise.py` and `check_motion.py` and adds two-sample tests at 5 sigma of what those
only bound. The follow rules have no stored golden trial, so the harness holds the probe's numbers to the spec's. The cases the rules do not cover
are `KNOWN_NOT_MODELLED` in the compare script, each with its reason. Design: [zombies](../../../docs/design/zombies.md).
