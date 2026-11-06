# Harness data_mods

Exact-tier harness for the mod layout (ledger row `data.mods.layout.001`, spec `spec/data/mods-layout.md`): which folders
are mods, the version folder choice, every `mod.info` key with its quirks, invalid mods, availability and requirements, the
enabled list (requirements first, in order), and the order of the mods' Lua files (shared pass, then server pass; one run per
relative path).

```
engine:  cargo run -p pz-content --release --example content_probe -- mods   (.local/engine/data_mods.jsonl)
compare: python3 tools/parity/data_mods/compare.py [--only ID,ID]
check:   python3 tools/parity/data_mods/compare.py --self-test
runner:  python3 tools/parity.py run data_mods
```

`cases.tsv`: the sets `main` (38 mods) and `edge` (29 mods) built by `tests/oracle/misc/mods_gen.py`, and the oracle run each
is compared with. The engine writes the rows the oracle's probe printed: `MOD <folder> | id=[..] name=[..] ... | available=..
| packs=.. tiledefs=.. | commonDir=.. versionDir=..` (all getters of the mod object), `DIR <folder> -> nil` for an invalid
mod, `ACTIVE <ids>` (the enabled list) and `LOG <markers>` (the quoted texts of the Lua files, in the order the passes run
them). The oracle's own mod `pzr_oracle` is left out on both sides. `zzm_dupid=zzm_dup2` in `main` tells the engine which
of two folders with one id the operating system listed first (the order is not defined by the game).

## Weaknesses

- The file overlay of the install (a mod file replacing an install file, experiment `over`), the `oneof` file choices (version
  folder else `common`), `workshop.txt`, the active-mods file `default.txt` and the `require` cycle (the original dies with a
  stack overflow; the engine rejects the list) are not in the harness; the Lua order function takes the install's file list as
  a parameter and the cases give none.
- Mod translation files are read for English only.
