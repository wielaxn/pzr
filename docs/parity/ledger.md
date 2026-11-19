# Behaviour ledger

The ledger is the project's list of behaviours, with their status. It replaces Horizon's port ledger, which
pairs each original method with the Rust function that ports it. That pairing is a derivation trail and is not
used here: rows are behaviours, not methods.

## Location and format

`spec/ledger/*.tsv`, one file per area. Columns:

| Column | Meaning |
|---|---|
| `id` | Stable id, for example `zombie.hearing.001` |
| `area` | Subsystem: data, world, characters, zombies, items, crafting, vehicles, lighting, render, population, pathfinding, net, ui, audio, lua-api, save |
| `behaviour` | One sentence a player could recognise |
| `tier` | exact, statistical, or free |
| `status` | `unspecified`, `source-only`, `specified`, `partial`, `implemented`, `spec-verified`, `verified`, `open` or `waived` (definitions below) |
| `spec` | Path under `spec/` |
| `harness` | Harness name, if any |
| `origin` | `clean` (Track C) or `ported` (Track P: written with the original's source as a reference; see [clean-room](../clean-room.md)) |
| `notes` | Open issues |

**Own file per area (owner, 2026-11-17):** a new area starts its own file (`zombies.tsv`, `animals.tsv`, `vehicles.tsv`). On 2026-11-17 the 16 small areas that sat inside `gameplay.tsv` and `multiplayer.tsv` (zombies, animals, vehicles, crafting, items, inventory, path finding, noise, physics, population, climate, time, world objects, PvP, factions, chat) moved to files of their own, 2984 rows before and after, ids unchanged. The same day the rest of `gameplay.tsv` followed by the topic in its id (`sim.sandbox.*`, `sim.loot.*`, `sim.fire.*`, and so on: 20 more files, the row's `area` set to the topic); the 18 `sim.animals.*` and 3 `sim.vehicles.*` rows stay in `gameplay.tsv` until the ledger agent that is editing `animals.tsv` and `vehicles.tsv` is done. `characters.tsv` holds the character rows that fit no topic file (224 rows moved out of `player.tsv`, which now holds only the player's own rows); body, skills, traits, clothing and movement keep their own files. Population is zombie population: its rows go into `zombies.tsv` (animal population into `animals.tsv`). Older files are by theme and still hold some rows of other areas; `tools/ledger_counts.py` counts by the `area` column, not by file. `backlog.tsv` stays as it is (`tools/open_items.py` reads it).

## Status words

| Status | Meaning |
|---|---|
| `unspecified` | Known to exist, no spec yet |
| `source-only` | Researched from the original's source only, not confirmed by a run or a data file |
| `specified` | Described in a spec; no engine code |
| `partial` | Built in part: some of the rule is in the engine, the rest is not |
| `implemented` | Built in the engine, not yet compared with the original |
| `spec-verified` | The original was measured (oracle run, golden, capture) and our spec model (a Python checker, or a capture compared with the spec) equals it; **our engine code does not do the behaviour and was not compared**. Not built |
| `verified` | Our engine code was compared with the original (a harness or golden-file test) and passes |
| `open` | A question or a choice is open |
| `waived` | Not reproduced, with a reason (and an owner decision when players would notice) |

Built = `verified` + `implemented` + `partial`; `spec-verified` is not built. When engine code for a `spec-verified` row is written, the row
moves to `implemented` and to `verified` once the harness compares that code (`tools/ledger_counts.py` counts the words and its `--check`
fails on a word not listed here).

**Headline score (owner, 2026-11-17).** The README's headline is not the raw row share (a feature's size is not its row count). It is
score = sum over the 11 README groups of weight x min(1, built / (0.8 x rows)), divided by the sum of the weights, so a group counts as
complete once 80% of its rows are built. The weights are the owner's choice and live in one dict, `GROUP_WEIGHTS` in
`tools/ledger_counts.py` (the cap is the constant `SATURATION` beside it); edit it there and run `python3 tools/ledger_counts.py --write`.
The formula is tested in `tests/test_ledger_score.py`. The "For the nerds" table in the README stays unweighted, every row equal.

## Special row families

- **Lua API rows.** One row per exposed class or function in the surface list ([lua](../design/lua.md)).
  `verified` means a harness or the compat suite exercised it.
- **Data hook rows.** One row per Lua function name referenced from the data scripts.
- **Format rows.** Save, map and asset formats the engine reads or writes.
- **Packet rows.** One row per packet type and per handshake or sequence step in the vanilla protocol.
- **Mod compatibility rows.** One per test mod: loads, runs, known API gaps.

## Rules

- A row moves to `verified` only when a harness passes against our engine code; a pass of a spec model alone is `spec-verified`.
- Code names its row with a `// ledger: ID` comment at the test (conventions, "Ledger tags"); `python3 tools/check_ledger.py` fails on an unknown id and warns on a tagged row below `implemented`; `--changed` lists the rows to move at the finish.
- `waived` needs a reason, and an owner decision when it affects what players would notice.
- Count rows by status per area in the project status; do not report a percentage as parity.
  Owner exception (2026-11-17): the README may show percentages of the ledger's own rows per area (`tools/ledger_counts.py`), with the
  denominator stated: a share of the researched rows, never a share of the whole game.

## Derived or fitted constants (owner, 2026-11-11)

A row whose behaviour carries a constant chosen to match measurements starts its `notes` with `fitted:` (the runs it was fitted on,
their number, and "replace with a rule when found"). A constant that follows from a rule, a data file or a public document needs no
mark but names its source in the spec. The rule and the hold-out check are in [conventions](../dev/conventions.md), "Derived or fitted,
and what else was happening". `grep -c '^.*\tfitted:' spec/ledger/*.tsv` lists the open fits.
