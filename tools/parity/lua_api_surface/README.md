# Harness lua_api_surface

Exact-tier harness for the Lua-visible API surface (spec `spec/lua-api/surface.md`; ledger rows `lua.api.surface.001`,
`lua.api.statics.001`, `lua.api.globals.001`, `lua.api.signatures.001`, `lua.api.events.001`). Roadmap step 6.2.

**Status 2026-11-06: green, 0 differences, no expected list (step 6.2 phase 2; see the last update below).** The older status text follows.

**Older status: partial, red on purpose (2026-11-05, step 6.2 first slice).** The engine side exists: `pz-lua-api` installs the
surface list into a VM (every name a placeholder) and the probe lists what the VM then holds. The list is game interface
data and is not committed: make it with `python3 tools/gen_lua_api/gen_lua_api.py` (reads `.local/golden/`, writes
`.local/lua-api/surface.txt`; later a `pz-prepare` step from the user's install). Without it the probe writes an engine
with no API and everything is "missing". The signature file is not written (the golden lists private members, which no
Lua-visible engine has). `compare.py` prints an `agreement` line per kind before the differences.

**Update 2026-11-06 (step 6.3 boot slice).** The probe boots the shipped Lua of the oracle install before it lists the VM (see
the `lua_boot_globals` README), so the 102 Lua-defined global functions exist (100 appear; `SpawnPoints` and `SpawnRegions` come
from map Lua) and the VM-library extras are gone. Agreement: global functions 848 of 850 equal (was 725), events 267, classes
1,044 of 1,044 with method names equal for 1,031, class tables 702 of 1,182 equal; differences 1,539 (was 1,670): 1,044
metatable keys (QUESTIONS `lua.bridge.metakeys.001`), 480 class tables (Java-value constants), 13 `getClass` and the 2 map functions.

## Oracle side

```
python3 tools/oracle/run.py --scenario api_dump          # plain server: names, 3,343 body lines, about 20 s
python3 tools/oracle/run.py --scenario api_signatures    # server with -Ddebug=true: parameter lists, about 25 s
```

Both start the stock server from `.local/oracle-install` with a scratch cache dir, run `PzrApiDump.lua`, and write
`.local/golden/<scenario>/<run>/`. Two valid runs must have identical body lines (the runner checks the previous run).
Validity checks: counts in the end line equal the lines, class lines sorted and unique, minimum counts (1,000 classes, 800
global functions, 200 events; 300 signature lines), no Lua error line, the usual server checks. A server abort in
`api_signatures` (some getters hang or abort a server without graphics) fails the run; the getters now skipped are the
patterns in `SKIP_PATTERNS`, the step being run is in `Lua/pzr_trace.txt` of a scratch dir kept with `--keep-scratch`.

## Engine side

```
python3 tools/gen_lua_api/gen_lua_api.py
cargo run -p pz-lua-api --release --example lua_api_probe -- surface        # writes .local/engine/lua_api_surface.jsonl
```

## Engine file formats

JSON lines, the same fields as the golden lines without the clock fields. `.local/engine/lua_api_surface.jsonl`:

```
{"kind":"class","class":"java.util.ArrayList","index_type":"table","meta_keys":["__index"],"methods":[...sorted names...]}
{"kind":"classtable","path":"ArrayList","class":"java.util.ArrayList","members":["class:userdata","new:function",...sorted "name:kind"...]}
{"kind":"global_function","name":"getPlayer","origin":"java"}      origin: java | java-overloaded | lua | library:<Lib>
{"kind":"event","name":"OnTick"}
```

Member kinds: `function`, `number`, `string`, `boolean`, `table`, `classtable`, `userdata`, `userdata-int`, `userdata-decimal`
(spec bridge V12). `.local/engine/lua_api_signatures.jsonl` (optional): `{"kind":"signatures","class":..,"methods":[{"sig":..,"n":..,"p":[..]}],"fields":[..]}`
with the same texts as the golden (declared members of the exact class, sorted).

## Compare

```
python3 tools/parity/lua_api_surface/compare.py --golden .local/golden/api_dump/<run>    # exit 0 equal, 1 differences, 3 blocked
python3 tools/parity/lua_api_surface/compare.py --self-test                              # checks the compare logic on the golden
```

Compared: class set, per class the method names and metatable keys; class-table set, members with kinds; global function
set with origin; event set; signatures where the engine file exists. Deferred: signatures for the 431 classes without an
instance (spec "Ranges").

**Update 2026-11-06 (phase 2).** 1,539 differences to 0, no `--expected` list for this harness. What cleared them: the object text hook
(patch 0047 of the Lua VM, so a class metatable holds only `__index`; 1,039), the special metatable shapes of the string, random,
coroutine, vector and stack entries (`oddities.rs`; 5 and 4), `getClass` only where the list has it (9 interfaces), members listed in
name order (3), typed Java-value constants from the `lua_values` run (477, `install.rs`) and the two global functions that map and server
files define (`boot/start.rs`; 2). The surface list now also carries `constant`, `shape` and `fired` records (see the generator).
