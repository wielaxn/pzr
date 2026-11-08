# Harness lua_boot_globals

Exact-tier harness for the Lua globals after the shipped Lua has booted in the server context and for the data-script
callback names (spec `spec/lua-api/boot-globals.md`; ledger rows `lua.api.boot.001`, `lua.api.hooks.001`). Roadmap step 6.3.

**Status: partial, red on purpose (2026-11-05).** `pz-lua` cannot boot the shipped Lua yet (step 6.3), so the probe lists
the globals of a VM that holds the Lua-visible API from `pz-lua-api` (see the `lua_api_surface` README for the list file)
and no shipped Lua: the globals and callbacks the shipped Lua defines are missing. `compare.py` prints an `agreement` line
per kind before the differences.

**Update 2026-11-06 (step 6.3 boot slice).** The probe now boots the shipped Lua of the oracle install (`.local/config.toml`
`[install] oracle`) as a dedicated server would: the game's library file, our library shim, `media/lua/shared`, then
`media/lua/server`, errors counted and never fatal (`crates/plugins/runtime/lua/src/logic/boot/`). Agreement: globals present 2,312 of 2,333,
equal in type, size and class 1,840 (before the boot: 1,751 and 1,301); callbacks 328 of 328 equal; 495 differences left, of
which 446 are class tables with Java-value constants (QUESTIONS `lua.api.constants.001`), 26 shipped-Lua tables from the 53 files
that fail on API not written yet, and the rest the globals in QUESTIONS `lua.boot.start-event.001`. The probe also writes
`.local/engine/lua_boot_report.jsonl` (one line per file with its error, the placeholders it called and the likely cause) and
`.local/engine/lua_boot.log`; options: `--install DIR`, `--no-boot`, `--report FILE`.

## Oracle side

```
python3 tools/oracle/run.py --scenario lua_globals     # about 20 s; 2,662 body lines
```

`PzrApiDump.lua` (`runGlobals`) lists every global of `_G` at the server start event, sorted by name, leaving out the
oracle mod's own `Pzr...` names, then looks up each callback name from `<cache>/Lua/pzr_callbacks.txt`, which the runner
writes from the install's `media/scripts` (`callback_candidates` in `tools/oracle/run.py`: fields starting `On` whose value
is a dotted name). Validity: global lines sorted and unique, the end line's counts equal the lines, at least 2,000 globals,
no Lua error, the usual server checks, identical to the previous valid run.

## Engine side

```
cargo run -p pz-lua-api --release --example lua_api_probe -- boot-globals   # writes .local/engine/lua_boot_globals.jsonl
```

## Engine file format

`.local/engine/lua_boot_globals.jsonl`, JSON lines:

```
{"kind":"global","name":"Events","type":"table","size":"267","class":""}        size: entries of a table, else ""; class: class name for class tables
{"kind":"callback","name":"Recipe.OnCreate.Foo","type":"function"}              type: Lua type of what the dotted path resolves to, "nil" if nothing
{"kind":"nonstring_key","key_value_types":"userdata->userdata"}
```

The engine must leave out any global it adds for its own tooling (name prefix `Pzr` is the oracle's convention) and
must resolve the same callback names (they are the `callback` lines of the golden run; `callback_candidates` in
`tools/oracle/run.py` is the scan that produced them).

## Compare

```
python3 tools/parity/lua_boot_globals/compare.py --golden .local/golden/lua_globals/<run>    # 0 equal, 1 differences, 3 blocked
python3 tools/parity/lua_boot_globals/compare.py --self-test
```

Not compared: nothing deferred; the client context is not in the golden.

**Update 2026-11-06 (phase 2).** 492 differences to 17, all of them excused in the local expected list. New: the compare takes
`--expected FILE` (`.local/lua-api/expected/lua_boot_globals.txt`, never committed): one line `<kind> <name> | until <what>` for each
difference that waits for work not done yet; the run prints `EXCUSED n of m differences as expected` with the reasons and their counts,
and fails on a stale entry (a listed difference that is gone), so the list only shrinks. Without the file nothing is excused. Engine side:
typed constants (446 class tables), the host API (`HostApi`: role, holders, `copyTable`, `getText`, list and vector, the event registry),
the package tables and function holders, and the server start (`boot/start.rs`: spawn regions, map spawn points, the engine-fired events
in the order the stock server fires them). Still short (see the list's reasons): `forageData`, `objects`, `regions`, ten table sizes
that wait for the script manager, the global object system methods and similar, and the one global with a non-text key.
