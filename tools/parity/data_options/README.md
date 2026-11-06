# Harness data_options

Exact-tier harness for the option files of the game: the 269 sandbox options with their files, presets, mod options and
world save; the 144 server options with `<server>.ini`, start-up flags and spawn files; the 157 client options in
`options.ini` (ledger rows `data.options.sandbox.001`, `data.options.server.001`, `data.options.client.001`; specs
`spec/data/sandbox-options.md`, `server-options.md`, `client-options.md`).

```
engine:  cargo run -p pz-data-options --release --example data_options_probe -- options   (writes .local/engine/data_options.jsonl)
compare: python3 tools/parity/data_options/compare.py [--only ID,ID] [--show N]
check:   python3 tools/parity/data_options/compare.py --self-test
runner:  python3 tools/parity.py run data_options
```

## Cases

`cases.tsv` lists one case per line: `id`, `kind`, input files (`;` separated, repository relative, `install:` prefix for
a file of the install, `-` for none), start-up flags, golden. The golden is an explore run id under
`.local/golden/explore` (the probes of `tests/oracle/options` dumped the state the game reached after reading the same
input, and the game's scratch folder holds the files it rewrote), `run#label` for a preset dump, a path for a file, or
`fatal` for an input the game refuses (the engine must refuse it too).

| Kind | Engine line | Compared with |
|---|---|---|
| `sandbox:table` | the 269 definitions | the `S` lines of the dump: order, type, table, short name, default, range, enum size |
| `sandbox:file` | values of all options after the server `SandboxVars` file; the rewritten file | the dump values; the scratch `Server/pzr_oracle_SandboxVars.lua` without comment lines |
| `sandbox:preset`, `saved_preset`, `zombies`, `world` | values of all options | the `S` / `P` lines of the dump |
| `sandbox:mod` | the options a mod file adds | the `S` lines for indexes 269 and up (type, range, page, translation keys) |
| `sandbox:save_write` | bytes of `map_sand.bin` | the file the game saved, byte for byte |
| `server:table`, `file`, `spawn_files` | definitions, values after the file and flags, rewritten file, spawn files | the dump; the scratch ini without comments, blank lines and the three random options; the spawn files byte for byte |
| `client:table`, `file`, `fresh` | definitions; the rewritten `options.ini` | the dump of the 136 listed options; the scratch `options.ini` byte for byte |

Lines of the engine dump are JSON objects with `case`, `kind` and the fields of the kind (`values`, `written`, `table`,
`options`, `hex`, `ok`); a case the probe could not run has `probe_error`.

## Weaknesses

- The tooltip and translated names are not compared (they need the translation tables; the harness `data_translations`
  covers the lookup rules). The comment lines of the written files are not written by the engine.
- Spawn region and spawn point files are compared only as created; running them (`SpawnRegions()`, `mergeTable`) needs
  the Lua runtime.
