# zombie_population

The Rust zombie population against the stock server's population runs (`spec/sim/zombie-population.md`, P1 to P22).

```
python3 tools/parity.py run zombie_population --fresh
python3 tools/parity/zombie_population/compare.py --prepare      # writes .local/engine/zombie_population/scenarios.jsonl
python3 tools/parity/zombie_population/compare.py --show         # prints the checker's own output for the first replicate
```

How it works is in `scenario.toml`. The checker `tests/oracle/sim/check_population.py` is the oracle's own: this harness points it at the
Rust censuses (`.local/engine/zombie_population/r<k>/<label>-engine-run/`) instead of the golden folder and reads its verdicts.
