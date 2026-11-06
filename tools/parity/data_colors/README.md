# Harness data_colors

Exact-tier harness for the game's system colour table (`Colors`: 144 names, the count line says 142) and the colour-blind palette (25 names)
that UI skins and the Lua read by name (ledger row `data.system.colors.001`; `spec/data/system-colors.tsv`, xui-skins
K14).

```
engine:   cargo run -p pz-data-entity-scripts --release --example data_entity_scripts_probe -- colors     (writes .local/engine/data_colors.jsonl)
compare:  python3 tools/parity/data_colors/compare.py [--engine FILE] [--golden RUN_DIR]
check:    python3 tools/parity/data_colors/compare.py --self-test
runner:   python3 tools/parity.py run data_colors
```

The golden is the explore run `20261103T204312Z-f129c4` (probe `tests/oracle/entities/probes/colors.lua`: every name in
the game's list order with its four float components printed with `%.6f`, then both counts). The engine prints the same
lines from the table it includes from `spec/data/system-colors.tsv`, and the count line from a constant measured in the same run (the game's
count function says 142 for 144 listed names; asked in `spec/QUESTIONS.md`); the harness therefore also guards the committed
table against the golden. Nothing is deferred. It starts no game server.
