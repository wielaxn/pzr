# Spike 2.5: probing the game's own Lua VM

Role: harness author. Date: 2026-11-03. Roadmap step 2.5 in [roadmap](../roadmap.md). Follows the load spike
([lua-load](lua-load.md)), which left the VM choice provisional until the game's own VM was measured.

Question: is stock Lua 5.1 or LuaJIT (the two `mlua` builds from spike 2.2) the closer match to the VM the game's
Lua really runs on?

Short answer: **neither matches, and 5.1 is the closer one on everything a mod author can see; keep 5.1 as the
base and plan a shim layer.** The game's VM is a different implementation (its own `_VERSION` string names it),
and it differs from both candidates in ways that matter more than the 5.1 versus LuaJIT difference: table
iteration order is insertion order, numbers print in a Java style, `%` has Java sign rules, `#` on tables with
holes differs, the standard library is cut down and extended, and the lexer accepts numeric suffixes that neither
candidate accepts.

## What was built

| Path | What |
|---|---|
| `tools/oracle_mod/media/lua/server/PzrLuaVm.lua` | The probe battery: 770 small snippets of our own (numbers, `tostring`/`format`, tables, sort, strings and patterns, math, globals and library members, syntax forms, metatables, errors and coroutines, `require`). Defines one global and runs nothing at load time. The same file runs in the game and in the spike. |
| `tools/oracle_mod/media/lua/{server,shared}/PzrOrder*` | 20 tiny marker files whose names test the load order (below). Each appends its own name to a global list. |
| `tools/oracle_mod/media/lua/server/PzrOracle.lua` | New scenario `luavm`: runs the battery on `OnServerStarted` and writes one JSON line per probe, the load-order list and the end line. |
| `tools/oracle/run.py` | Validity checks for `luavm` (every probe present once, counted by the end line, no fatal log pattern). |
| `tools/oracle/luavm_compare.py` | Diffs the newest valid game run against the spike outputs and prints the group tables below. |
| `spikes/lua-load/src/main.rs` | Runs the shared battery in the VM chosen at build time (`--probe-only` skips the file-loading part), also after running the game's `stdlib.lua`. Load order changed to what the game does. The old `probe.lua.in` is gone; its probes are in the shared file. |

Commands:

    python3 tools/oracle/run.py --scenario luavm                        # about 22 s, one server run
    cd spikes/lua-load
    cargo build --release -j 4 --features lua51  && ./target/release/lua-load-spike --probe-only
    cargo build --release -j 4 --features luajit && ./target/release/lua-load-spike --probe-only
    python3 tools/oracle/luavm_compare.py --full --out .local/spikes/lua-load/vmprobe_compare.tsv

Outputs stay local: `.local/golden/luavm/<run>/` (game, with `server.log`) and `.local/spikes/lua-load/vmprobe_*.jsonl`
and `vmprobe_compare.{tsv,txt}`. The stock server was run from `.local/oracle-install/` with a scratch cache
directory; nothing touched the real install or `~/Zomboid`.

Validity: runs `20261103T081306Z-78e085` and `20261103T081328Z-3c3585` are valid and give identical results for all
770 probes. Earlier runs while the battery was being written were discarded or superseded (a probe file that did
not compile, then probes that killed the host loop, then an endless `gmatch`); they are under `.local/golden/luavm/`.

## How the game's VM was identified and what it can do

- `_VERSION` is a string naming a Java implementation (a Lua 5.1 interpreter written for Java, with the "J2SE"
  tag). The game's Lua is not a C Lua.
- `loadstring` and `setfenv`/`getfenv` exist and work, so a battery of compiled snippets is possible. `load`,
  `loadfile`, `dofile`, `next`, `xpcall`, `io`, `debug`, `package` and `os.clock/getenv/exit/remove/rename/execute`
  are absent. `math.random` and `math.randomseed` are absent (the game has its own random functions).
- The game ships `stdlib.lua` in the install root (a Lua file that replaces `assert`, `ipairs`/`pairs`, `table.sort`,
  `string.len/rep/gmatch`, `math.max/min` and `coroutine.wrap`). It is a runtime input (class A). The probes agree
  with it exactly where it applies (sort call counts, an endless empty-match `gmatch`), so the game evidently runs it
  at VM start. Its `ipairs`/`pairs` just re-export `table.ipairs` and `table.pairs`, which the host provides.
- Added members that Lua code can see: `string.split/trim/contains/sort`, `table.isempty/newarray/wipe/pairs/ipairs`,
  `math.clamp/sign/length2/length2sq/isBetweenInclusive/rangesOverlap`. These are API surface (class D), not VM
  semantics, and belong to the API list.

## Result: how often each candidate agrees with the game

751 probes are comparable (19 depend on files that only the game server has and are excluded from the counts).
"Lenient" counts two errors as the same result, because error texts always differ between VMs.

| | Lua 5.1 | LuaJIT | 5.1 + game `stdlib.lua` | LuaJIT + game `stdlib.lua` |
|---|---|---|---|---|
| agree with the game, exact text | 450 | 436 | 462 | 449 |
| agree with the game, lenient | 495 | 471 | 507 | 484 |
| differ from the game, lenient | 256 | 280 | 244 | 267 |

Only 5.1 agrees: 41 probes. Only LuaJIT agrees: 17. Neither agrees: 239 (lenient). By group, lenient, 5.1 / LuaJIT:

| group | probes | 5.1 | LuaJIT |
|---|---|---|---|
| number to string | 121 | 66 | 70 |
| string to number, coercion | 48 | 43 | 42 |
| format and tostring | 91 | 72 | 69 |
| table iteration order | 25 | 5 | 4 |
| table length, insert, remove, select, unpack | 41 | 27 | 29 |
| table.sort | 13 | 6 | 6 (12 and 12 with `stdlib.lua`) |
| string library and patterns | 63 | 51 | 50 |
| math | 34 | 15 | 14 |
| globals and libraries | 150 | 81 | 76 |
| syntax | 81 | 72 | 57 |
| metatables | 30 | 24 | 24 |
| errors, coroutines, closures, load | 52 | 32 | 29 |
| other | 2 | 1 | 1 |

The totals are close because most probes are things every Lua 5.1-family VM does alike. What decides the choice is
the list of differences, below. The 17 probes where only LuaJIT agrees are cosmetic: the sign of printed `nan`,
`%f` of infinity, `unpack` of a table with a hole, `#` after clearing a middle element, the missing deprecated
`math.mod`/`string.gfind`/`table.setn`, and a shebang line. The 41 where only 5.1 agrees are what a mod author
can hit: syntax LuaJIT accepts and the game rejects, the escape rules, extra globals, strict `%s`, yield across
`pcall`.

## The open questions from the load spike

| Question | Game VM | Lua 5.1 | LuaJIT | Closer |
|---|---|---|---|---|
| Table iteration order (`pairs`) | Insertion order, always: string keys `a..j` give `a..j`; inserted `j..a` gives `j..a`; integer keys assigned 3,1,2 give 3,1,2; 300 integer keys assigned downward come back downward; hash keys then array keys come back as inserted; deleting and re-adding a key moves it to the end; overwriting keeps its place; 72 pseudo-random string keys come back in insertion order | Hash order (differs from the game on 20 of 25 order probes) | Different hash order (differs on 21 of 25) | Neither; shim needed |
| `tostring` of numbers | Java style: `0.1`, `0.3333333333333333`, `0.30000000000000004`, `100000000000` up to `10^13`, then `1.0E14`; `9.007199254740992E15` for `2^53`; `9.9E-4` below 0.001; `1.23456785E7` for 12345678.5; integral values print without `.0`; `-0` prints `0`; `inf`, `-inf`, `nan` | `%.14g`: `0.33333333333333`, `0.3`, `1e+14`, `-0`, `-nan` for `0/0` | Same as 5.1 except `nan` has no sign | Neither (LuaJIT only on the sign of nan) |
| Concatenation, `table.concat`, `%s` of numbers | Same Java style as `tostring` (`1.0E15`) | `1e+15` | `1e+15` | Neither |
| `string.format` `%d`, `%5.2f`, `%x`, `%g` | Same as C for ordinary inputs; differs for huge or negative inputs (`%d` of `2^62` prints a rounded 4611686018427388000, `%x` of -1 is 32-bit, `%.2f` of 0.005 is `0.00`, `%.20f` of 0.1 is zero padded) | C behaviour (64-bit wraparound for huge `%d`) | Same as 5.1 | Neither on edge cases; both agree with the game on ordinary formats (59 of 74 `format` probes, errors folded) |
| `%s` with a table that has `__tostring` | Error (only strings and numbers accepted; `nil`, booleans and tables raise) | Error | Works, calls `__tostring` | 5.1 |
| `tostring` of such a table | Calls `__tostring` (`"obj"`); a number returned is printed as `5.0` | Same call; returns number 5 | Same | Both (minor) |
| Integer versus float | One number type, doubles; `3 == 3.0`, `type` is `number`; `tostring(3.0)` is `3`; no 64-bit integers: `9007199254740993` is rounded, `2^31 + 1` is exact | Doubles | Doubles | Both |
| `%` (modulo) | Java sign rule: `-7 % 3` is `-1`, `7 % -3` is `1` | Lua rule: `2` and `-2` | Lua rule | Neither; VM change needed |
| `#` with holes | `#{1,2,nil,4}` is 2, `#{nil,nil,3}` is 0, `t[1],t[2],t[4]` assigned gives 2; clearing the middle of `{1,2,3}` gives 1 | 4, 3, 4; middle clear gives 3 | Same as 5.1 except the middle clear gives 1 | Neither |
| `unpack({1,nil,3})` count | 1 | 3 | 1 | LuaJIT |
| Strings | Unicode text, not bytes: `\195\169` becomes one character (`#` is 1, `byte` gives 233), `upper` handles non-ASCII | Bytes | Bytes | Neither; a real gap for translations |
| `table.sort` | Quicksort from `stdlib.lua`; accepts `<=` comparators and "always true" comparators, 3 comparator calls for 3 elements, not stable, order of equal keys differs from C | Raises on those; different call counts and equal-key order | Same as 5.1 | Neither; but running the game's own `stdlib.lua` makes both agree on sort (call counts and equal-key order identical) |
| Extra globals | No `bit`, `jit`, `ffi`, `bit32`, `utf8`, `table.move`, `table.unpack`, `goto`, `table.getn/maxn/foreach/setn`, `math.mod`, `string.gfind`; has `unpack`, `loadstring`, `setfenv`, `getfenv` | Extra: `table.getn/maxn/foreach`, `math.mod`, `string.gfind`, `io`, `os.*`, `package`, `debug` | Extra: `bit`, `jit`, `ffi`, `table.move`, `coroutine.isyieldable`, plus the same libraries | 5.1 (fewer extras to remove) |
| `goto` and label syntax | Rejected | Rejected | Accepted | 5.1 |
| Unknown backslash escape (`'\q'`) | Accepted, keeps the character (`q`) | Accepted | Rejected | 5.1 |
| `'\x41'` | Not a hex escape: the value is `x41` | Same | Value `A` | 5.1 |
| Numeric literal with a type suffix (`1.5f`, `1f`, `1.5F`, `1d`) | **Accepted**, value 1.5 / 1 (a letter `f`, `F`, `d`, `D` after a number is ignored); `1L`, `1ULL`, `0b1`, `0xA.8p1`, `1_000` are rejected | Rejected | Rejected (and accepts `1ULL`, `0b1`, `0xA.8p1`) | Neither; lexer patch needed in either |
| `require` of a missing module | Logs `WARN ... require("x") failed` and **returns normally** with nothing; the calling file keeps running; `require(nil)` also returns | Raises an error | Raises an error | Neither; shim |
| `require` and letter case | Case-insensitive: a file `PzrOrder/aa.lua` is found as `pzrorder/AA`; shipped `Fluids/ISFluidUtil` as `fluids/isfluidutil` (no warning); a found module is not run again | Not applicable | Not applicable | Game rule recorded |
| `require` name forms | Needs the exact slash form: `x.lua` suffix, backslashes, a leading slash and dots all fail with the warning | | | Game rule recorded |
| Yield across `pcall` | Works | Works | Yield goes through but resumes differently (status stays `suspended`) | 5.1 |
| Coroutine edge cases | An error inside `coroutine.wrap` that propagates out through `pcall` brings down the calling context ("Internal Kahlua error", the run had to resume from the next probe); a yield across a metamethod does too | Clean errors | Mostly works | Neither (the game's behaviour here is a defect; do not copy) |
| Deep recursion | 5000 non-tail calls raise "Stack overflow"; 190 non-tail calls and 20000 tail calls are fine | 5000 fine | 5000 fine | Neither; limit differs |
| Error message text | Java-flavoured and often empty; always an error where the others raise one | C Lua texts | LuaJIT texts | Not compared (lenient) |

Raw rows for every probe are in `.local/spikes/lua-load/vmprobe_compare.tsv`; `luavm_compare.py --full` prints each
probe where any variant differs.

## What the shipped `stdlib.lua` buys

Running the game's own `stdlib.lua` first (after giving it two stand-in functions for `table.pairs` and
`table.ipairs`, which the game's Java side provides) moves 12 probes on 5.1 and 13 on LuaJIT into agreement and loses none:
`table.sort` (call counts, equal-key order, comparator rules, yield inside a comparator), `gmatch` with an empty
match (it loops forever in the game; the battery caps it), `math.max()` with no arguments, `assert`, and (LuaJIT only) a few more; the game's behaviour matches that Lua file exactly in these probes. This is the
cheapest fix and needs no engine code beyond providing those two functions. Everything else in the "neither"
column needs engine or VM work.

## Load order inside a folder

Observed through marker files in our mod, with names chosen so that different sort rules give different lists
(the files were created in a different order from any candidate rule, so a sorted result is not the file
system's order). Server root, as loaded:

    PzrOrder.lua, PzrOrder/10, 9, _u, aa, AB, ac, Ba, dm, dm/inner, dmx, Dn/inner, do, Zed, zz

Shared root: `PzrOrder.lua, PzrOrder/s0, PzrOrder/S1`.

What this shows:

- The comparison is on the whole relative path as one string, ASCII case-insensitive (lowercase fold: `_u` sorts
  before `aa`, `AB` between `aa` and `ac`, `Zed` before `zz`), bytewise within that; not natural order (`10` before
  `9`).
- A file sorts before a directory of the same stem (`dm.lua` then `dm/inner.lua` then `dmx.lua`): `.` is lower
  than `/`. The load spike sorted entry names within each directory and walked depth first, which puts the directory
  first. Corrected in the spike: the new order changes no outcome (same counts for all three contexts and both VMs).
  In the shipped tree it matters in exactly two places, both under `server/WorldGen` (`Biomes.lua` with `biomes/`,
  `Features.lua` with `features/`); `shared` and `client` orders are identical under both rules.
- Roots: shared (shipped, then mod) loads before server (shipped, then mod). A marker in the mod's shared folder saw
  the shipped shared globals present and the shipped server globals absent; a marker in the mod's server folder saw
  both present. `client` is not loaded by a dedicated server and could not be observed.
- A second `require` of a loaded name, in any letter case, does not run the file again.

Limits: the order of the shipped folders themselves is inferred (same loader, rule shown on our files), not observed
file by file; the six shipped files that log a failed `require` appear in the log in an order consistent with the
rule (`shared/BodyDragging`, `shared/Camping`, `shared/TimedActions`), but a `require` chain can also explain that.

## The two odd syntax cases and the missing modules

Both are file paths only; no file text is quoted.

- `shared/Fluids/ISFluidEmptyAction.lua` (the file that holds a numeric literal with a type suffix, rejected by both
  candidates): **the game loads it.** The server log has no error line for it and the global it defines exists
  afterwards (a table), as does the global from its neighbour file. The probe `1.5f` compiles in the game and
  evaluates to 1.5, so the lexer ignores a trailing `f`, `F`, `d` or `D` (not `L` or `U`).
- `client/Foraging/ISZoneDisplay.lua` (unknown backslash escape, rejected by LuaJIT): the file is client-only and a
  dedicated server does not load it, so the file itself was not observed. The game's compiler accepts an unknown
  escape and keeps the character, like stock 5.1, so it would load.
- What the log shows for a file that does not compile: `SEVERE: Error found in LUA file: <path>` followed by the
  compiler message (observed on one of our own probe files while the battery was being written), after which the
  server carried on starting. So a bad file is skipped with a logged error and the game continues.
- Missing modules: the stock server log shows six failed `require` calls from three shipped files:
  `shared/BodyDragging/corpseStorageCheck.lua` (three), `shared/Camping/ISCampingMenu.lua` (one) and
  `shared/TimedActions/ISInventoryTransferUtil.lua` (two); the missing names are not in the server's folders
  (the spike finds them in neither `shared` nor `server`; they are client modules). Each is logged as `WARN ... require("<name>") failed` and **the calling file
  continues**; the load spike's `require` raised an error instead and so stopped each file at its first failure
  (it counted three missing names on the server where the game logs six). The client-only missing names (four) and
  the two case-only names under `DebugUIS` could not be observed on a dedicated server; the case rule above says
  the game resolves the two case-only names.

## Recommendation

**Keep stock Lua 5.1 (vendored, `mlua` feature `lua51`) as the base VM and as the compat target. Do not flip to
LuaJIT on the strength of this probe.** Reasons:

1. The game's VM matches neither, so there is no "closer" VM that comes for free. The question becomes which one
   is cheaper to bring in line, and which one a mod author can trip on less.
2. Where a mod author can see a difference, 5.1 is nearer: same escape rules, same rejected syntax (no `goto`,
   no bit operators, no `0b`), strict `%s`, no extra `bit`/`jit`/`ffi` globals to hide, yield across `pcall`.
   LuaJIT would need a lexer patch (escapes, `\x`), removal of three globals and of `goto`, and still has the
   shared problems.
3. The shared problems (insertion-order tables, Java-style number text, Java `%`, `#` with holes, numeric suffixes,
   Unicode strings) need changes inside the VM or a wrapper layer either way. They are small, local patches in the
   plain 5.1 sources (`ltable.c`, the number-to-string and modulo macros, `llex.c`'s number reader); LuaJIT's table,
   formatter and JIT fast paths make the same changes much harder and a missed one silently wrong in compiled code.
4. LuaJIT's one real argument, speed, is untested for per-tick Lua cost and the load spike showed no difference at
   load time. Keep the LuaJIT build in the compat suite as a performance candidate; if a handler-heavy benchmark
   shows a large win, the shims above are the cost of switching.

Shim list for the Lua runtime (each is a ledger or runtime task, ordered by how visible it is to Lua code):

1. Run the game's `stdlib.lua` unmodified at VM start, after providing `table.pairs` and `table.ipairs`.
2. Insertion-ordered tables (`pairs`, `next` order) as the game has them. The biggest compatibility item: shipped
   and mod code iterates string-keyed tables and expects declaration order. Needs an ordered table in the VM or a
   side order list.
3. Number to string in the game's style (`tostring`, `..`, `table.concat`, `%s`), `%` with the Java sign rule, and
   `#` on tables with holes.
4. Lexer: accept a trailing `f`/`F`/`d`/`D` on a decimal number (1,395 shipped files, one needs it).
5. `require`: log a warning and return nothing for a missing module instead of raising; case-insensitive lookup;
   the exact name forms above; sorted loading by the rule above.
6. Library surface: remove `io`, `debug`, `package`, `os.clock/getenv/exit/...`, `load*`, `dofile`, `next`, `xpcall`,
   `math.random`, `table.getn/maxn/foreach/foreachi/setn`, `math.mod`, `string.gfind`, `string.dump`; add the Java-side
   members (`string.split/trim/contains`, `table.isempty/newarray/wipe`, `math.clamp/sign/...`) from the API list.
7. Strings as Unicode text (length, `sub`, `byte`, `upper` on non-ASCII). Open design question: a patched string
   library over UTF-8 bytes is possible, a different string type is not.

## Honest limits

- The probes are ours (770), a sample not a proof. Differences not covered by a probe are unknown; the battery can
  be extended and rerun in 22 s.
- Only the dedicated server's Lua context was observed (shared and server folders). A client VM is the same
  interpreter but could have a different set of added members; client-only load behaviour (the foraging file, client
  missing modules, `client` folder order) was not observed.
- The order rule was measured on our mod folders (same loader assumed) and checked only for consistency against the
  shipped files; two collisions in the shipped tree are affected by it.
- Strict counts treat every difference in text as a mismatch, including harmless ones (error texts, `-nan`). The
  lenient counts only fold error-versus-error. Neither weighs a probe by how often real code hits it. The
  qualitative list, not the totals, is the evidence.
- The spike builds are mlua's vendored 5.1 and LuaJIT with `unsafe_new` (all standard libraries including `debug`).
  Host behaviour that is not the VM (time zone in `os.time`, process environment) is not comparable and is left out
  of the table. Stock 5.1 pools the constants `0` and `-0` in one function, so a `1/0` written next to a `-0`
  constant printed `-inf` in an earlier version of the battery; the battery now computes division by zero at run
  time. Real, but only for code that writes `-0`, and the game has no negative zero at all.
- The game's behaviour for coroutine errors and yields across metamethods is a defect of that VM; it is recorded,
  and probably should not be copied.
- Nothing from the game's Lua files is quoted here; `stdlib.lua` was run as data and described by the names of the
  functions it replaces.
