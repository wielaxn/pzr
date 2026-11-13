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
| `status` | `unspecified`, `specified`, `implemented`, `verified`, or `waived` |
| `spec` | Path under `spec/` |
| `harness` | Harness name, if any |
| `origin` | `clean` (Track C) or `ported` (Track P: written with the original's source as a reference; see [clean-room](../clean-room.md)) |
| `notes` | Open issues |

## Special row families

- **Lua API rows.** One row per exposed class or function in the surface list ([lua](../design/lua.md)).
  `verified` means a harness or the compat suite exercised it.
- **Data hook rows.** One row per Lua function name referenced from the data scripts.
- **Format rows.** Save, map and asset formats the engine reads or writes.
- **Packet rows.** One row per packet type and per handshake or sequence step in the vanilla protocol.
- **Mod compatibility rows.** One per test mod: loads, runs, known API gaps.

## Rules

- A row moves to `verified` only when a harness passes.
- `waived` needs a reason, and an owner decision when it affects what players would notice.
- Count rows by status per area in the project status; do not report a percentage as parity.

## Derived or fitted constants (owner, 2026-11-11)

A row whose behaviour carries a constant chosen to match measurements starts its `notes` with `fitted:` (the runs it was fitted on,
their number, and "replace with a rule when found"). A constant that follows from a rule, a data file or a public document needs no
mark but names its source in the spec. The rule and the hold-out check are in [conventions](../dev/conventions.md), "Derived or fitted,
and what else was happening". `grep -c '^.*\tfitted:' spec/ledger/*.tsv` lists the open fits.
