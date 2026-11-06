# Harness save_roundtrip

Exact-tier harness for the Rust save codecs in `pz-save`: ledger rows `save.files.roundtrip.001`,
`save.chunks.container.001`, `save.chunks.squares.001`, `save.chunks.objects.001`, `save.chunks.erosion.001`,
`save.items.record.001`, `save.items.container.001`, `save.dictionary.001`, `save.small.files.001`, `save.corpse.001`,
`save.mannequin.001`, `save.objects.classes.001`, `save.empty.blocks.001`, `save.bool.bytes.001`, `save.player.tail.001`,
`save.animal.001`, `save.db.players.001` and `save.db.vehicles.001`. Specs `spec/save/`.

## Why there is no oracle run

The formats were specified from worlds written by the stock server (class B): ten golden worlds (`s1`, `s2`, `s2a`, `s3` to `s8`)
under `.local/golden/save/<name>/world`, copied from oracle scratch folders (`tools/save/README.md`). Reading each file
and writing it back is the check: the codec must give the same bytes. The Python reference codecs in `tools/save/`
were written from the same specs and give the second set of numbers (`python3 tools/save/roundtrip_world.py`).

## What is compared

| Kind | Where | Spec count |
|---|---|---|
| chunk files `map/<cx>/<cy>.bin` | the ten golden worlds | 4,416 |
| player rows (`players.db` `data` blobs) | the ten golden worlds, read with the `sqlite3` command line tool | 10 |
| vehicle rows (`vehicles.db` `data` blobs) | same | 71 |
| `WorldDictionary.bin` | the oracle scratch worlds (the golden worlds when there are none) | 69 |
| `gos_*.bin` | same | 310 |
| `global_mod_data.bin` | same | 62 |
| `id_manager_data.bin` | same | 60 |
| `important_area_data.bin`, `reanimated.bin` | same | no spec count |

Every counted file must re-encode identically (no tolerance). The chunk files need the item kinds: the test builds them
from each world's own dictionary and `.local/golden/save/item_classes.tsv` (`tools/save/item_kinds.py`). The report
also gives how many items kept their extras as bytes (map items, unknown registry ids) and a census of what the chunk files
held (bodies by kind, mannequins, animal tracks, butcher hooks, hutch and nest-box animals, vehicle parts). The database rows
are read with `sqlite3 -readonly <db> "select hex(data) ..."` run by the test (no SQLite crate is a dependency); without the
tool those rows are not counted and the run is BLOCKED.

## How it runs

```
python3 tools/parity.py run save_roundtrip
```

1. `compare.py --clear` removes the old report.
2. `cargo test -p pz-save --test golden_roundtrip` runs with `PZR_SAVE_REPORT` naming
   `.local/engine/save/save_roundtrip_report.json`. With that variable the test writes the counts and leaves the
   verdict to the compare script; without it the test asserts by itself. When the golden worlds are missing the test
   prints a skip notice and passes (a clean checkout stays green).
3. `compare.py` checks the golden worlds exist, reads the report and prints one line per kind.

Exit status of `compare.py`: 0 all identical and the spec's counts reached; 1 a file differs or the report is
missing; 3 BLOCKED (golden worlds missing, or fewer files than the spec counts were available, as when the scratch
worlds were cleaned up: the ten golden worlds alone hold 10 dictionaries, not 69).

The scratch worlds are not part of the pass key (their number grows with every oracle run, so the totals can be
above the spec's numbers; they are checked as "at least").
