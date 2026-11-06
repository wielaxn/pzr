# tools/save: reference codecs for the vanilla save formats

Python 3.11+, standard library only. Written by a spec writer for measurements; the Rust reader and writer (`pz-save`) are built from `spec/save/`, not from these files.
Every codec describes a record once (`pzbin.Stream`) and runs it in both directions, so "decode, then encode, bytes equal" tests the description.

| File | Record |
|---|---|
| `pzbin.py` | big-endian stream, symmetric read/write |
| `chunkfile.py` | map chunk file (`spec/save/chunk-files.md`), mannequins and the animal track and butcher hook classes (`corpses.md`) |
| `corpse.py` | dead body record of a square's body list, container with worn and attached indices (`spec/save/corpses.md`) |
| `playertail.py` | the player blob after the inventory: statistics, body damage, experience, effects, tables (`spec/save/vehicles-players.md` D8 to D16) |
| `items.py` | items, containers, visuals, devices (`item-records.md`) |
| `lua_table.py` | Lua table record, entity block (`primitives.md` E7, E8) |
| `vehicle.py`, `character.py` | vehicle blob, player blob (head and, through `playertail.py`, the tail) (`vehicles-players.md`) |
| `worlddict.py` | `WorldDictionary.bin` |
| `worldfiles.py` | `global_mod_data.bin`, `gos_*.bin`, `id_manager_data.bin` |
| `worlddir.py` | world folder helpers: item registry from `WorldDictionaryReadable.lua`, item kinds from `.local/golden/save/item_classes.tsv` (make it with `item_kinds.py`) |
| `roundtrip_chunks.py`, `roundtrip_db.py`, `roundtrip_world.py` | counts: files decoded and re-encoded identically |

Golden worlds: run a probe with `python3 tools/oracle/sim.py --script tests/oracle/save/probes/s2_items.lua --id save_s2 --bot --keep-scratch --port 27842`, copy
`.local/scratch/sim-<run>/Saves/Multiplayer/pzr_oracle` to `.local/golden/save/<name>/world`, then `python3 tests/oracle/save/check_save.py`. Golden worlds are never committed.

Corpse, object and player probes (`tests/oracle/save/probes/`): `s3_corpses.lua`, `s4_corpses_more.lua` (bodies; run with `--sandbox Zombies=3`, s4 also `--sandbox HoursForCorpseRemoval=240`), `s5_objects.lua`,
`s5b_objects.lua` (object classes, mannequins), `s6_empty.lua` (empty optional blocks), `s7_player.lua` (the bot's stats, wounds, recipes: the row saved on quit sometimes keeps the defaults; repeat the run until the
row is longer than 4,000 bytes). Several agents may run servers at once: find your scratch folder by the probe's first comment line in `Lua/pzr_sim_script.lua`, not by the newest folder.
