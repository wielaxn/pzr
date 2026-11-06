# Harness data_legacy_kinds

Exact-tier harness for the script kinds that have no stock block: string lists, item filters, fluid filters, unique
recipes and the legacy `recipe` (ledger row `data.scripts.legacy.001`; spec `spec/data/unused-kinds.md`).

```
engine:   python3 tests/oracle/legacy/make_legacy_mod.py
          cargo run -p pz-content --release --example content_probe -- legacy-kinds --mod T48=.local/scratch/legacy_mod/T48
          (writes .local/engine/data_legacy_kinds.jsonl)
compare:  python3 tools/parity/data_legacy_kinds/compare.py [--engine FILE] [--golden RUN_DIR]
check:    python3 tools/parity/data_legacy_kinds/compare.py --self-test
runner:   python3 tools/parity.py run data_legacy_kinds
```

The golden is experiment E33 (explore run `20261103T204622Z-d68207`: the invented script file
`tests/oracle/legacy/scripts/e33_legacy_kinds.txt` in mod T48, probe `tests/oracle/legacy/probe_e33.lua`; the same
cases as the 22 expectations of `tests/oracle/legacy/check_e33.py`). The engine reads the same file as a mod and prints
facts: list values, the items each filter lets through among the nine probe items, the fluid filters' kind, single-fluid
flag, categories and fluids, the unique recipes' items and bonuses, the legacy recipes' ingredient lines. The compare
extracts the same facts from the golden's dump lines and requires equality for all 21 invented scripts, including the
ones the game drops (disabled list, unique recipe with a bad number), and zero stock scripts of the five kinds.
Nothing is deferred. It starts no game server.

The golden's printed text of a fluid filter is `<cats=[..]><fluids=[..]><strings=n>`; the compare reads these three
pieces from it and checks the engine's categories, fluids and name count against them. The Lua API calls that find a
script by name (`getStringList`, `getItemFilter`, ...) belong to `pz-lua-api`.
