# Spike 2.6: stock Lua 5.1 with patches, or a Lua VM written in Rust

Role: harness author / implementer (Track C, observation and measurement). Date: 2026-11-03. Roadmap step 2.6 in
[roadmap](../roadmap.md). **This note is input for the owner's design decision. It does not make the decision.**
Follows [lua-load](lua-load.md) (spike 2.2) and [lua-vm-probe](lua-vm-probe.md) (spike 2.5).

Scope rule, stated once: "patch" in this note means a patch to **the Lua interpreter's own C source** (the vendored
Lua 5.1.5 that `mlua` builds). The game's Lua scripts (`media/lua`) and Workshop mods are never edited, patched or
rewritten under any option; they run as they are. Nothing in the cost comparison assumes otherwise.

Code and outputs: `spikes/lua-load/` (analysis scripts in `analysis/`, interpreter patches in `patches/`; the
spike's `src/` gained `--trace`, `--bench` and `--eval` modes). Raw outputs are under `.local/spikes/lua-load/`
(not in the repository). No game text is quoted anywhere here; the game's Lua was read as data only (counts, file
paths and line numbers).

## Short answer

1. Option (a), stock Lua 5.1.5 with a small patch series plus a shim layer, is cheap and works. Four interpreter
   patches totalling **131 added lines in 5 C files** (insertion-ordered tables, Java-style number text, Java `%`,
   numeric-suffix lexer rule), plus the game's own `stdlib.lua` and a 27-line library-surface shim, take the
   770-probe battery from **507 to 665 of 751 comparable probes** (67.5% to 88.5%, lenient; 462 to 602 strict),
   with no probe getting worse. The patched interpreter was built through `mlua` unchanged.
2. Load-time behaviour of the shipped Lua is almost insensitive to table order: in 2,833 `pairs` calls on tables of
   two or more entries, 92% saw a different key order between stock Lua 5.1 and an insertion-ordered build, and
   exactly **2 effects** changed in 1,395 files (one reordering of handler registrations, one data table with 12
   changed numbers). Run-time behaviour is not measured by that test; the static scan says it matters there
   (menus built in `pairs` order, first-match loops).
3. Option (b), a Rust VM, has a credible starting point (`rilua`, a safe-Rust port of Lua 5.1.1, Apache-2.0, young)
   but no mature option exists; the estimate is months, and the VM runs 1.7x to 3x slower than C Lua on the
   published numbers.
4. Recommendation (details at the end): **start with (a)**, keep the patch series as the only place VM semantics
   live, and keep (b) open behind specific measured triggers (listed below). The work to switch later is limited
   because the shipped Lua, the API surface and the probe battery are the same for both.

## 1. How much does real Lua depend on the differences? (static scan)

Tool: `spikes/lua-load/analysis/scan_lua_usage.py`. It strips comments, tokenises, and counts. Inputs: the pinned
install's `media/lua` (1,395 files, 440k lines) and the 233 installed Workshop items (8,661 `.lua` files; 8,333 under
`media/lua`, of which 6,175 have unique content because items carry several version folders; the other 328 are
data-like files outside `media/lua` and are left out). Counters count unique-content files only, so an item copied
into `42/` and `42.13/` counts once. Columns: S = shipped, M = Workshop mods.

| | S shared | S client | S server | S total | M shared | M client | M server | M total |
|---|---|---|---|---|---|---|---|---|
| Files (unique content) | 376 | 725 | 294 | 1,395 | 2,516 | 2,742 | 917 | 6,175 |
| Lines (unique) | 86,021 | 222,474 | 131,972 | 440,467 | 399,502 | 477,560 | 133,138 | 1,010,200 |
| `pairs(` loops | 142 | 424 | 56 | 622 | 1,075 | 1,697 | 329 | 3,101 |
| `ipairs(` loops | 129 | 1,034 | 69 | 1,232 | 1,030 | 2,406 | 280 | 3,716 |
| `next` called as a function | 1 | 1 | 0 | 2 | 3 | 2 | 0 | 5 |
| `pairs` loops whose body has an order-visible effect (any of the five rows below) | 29 | 124 | 15 | 168 | 325 | 584 | 92 | 1,001 |
| ... body appends to a list | 11 | 54 | 5 | 70 | 255 | 278 | 61 | 594 |
| ... body adds UI or menu entries | 0 | 43 | 0 | 43 | 0 | 38 | 0 | 38 |
| ... body prints or logs | 13 | 20 | 4 | 37 | 50 | 31 | 15 | 96 |
| ... body concatenates in loop order | 6 | 11 | 5 | 22 | 14 | 34 | 12 | 60 |
| ... body draws random numbers | 3 | 2 | 2 | 7 | 20 | 234 | 14 | 268 |
| `pairs` loops that only exit early (first match wins) | 11 | 47 | 10 | 68 | 189 | 233 | 34 | 456 |
| `pairs` loops followed by `table.sort` within 60 tokens | 3 | 16 | 0 | 19 | 56 | 66 | 1 | 123 |
| `pairs` over a name that the same file fills from a string-keyed literal | 38 | 7 | 1 | 46 | 102 | 68 | 35 | 205 |
| `tostring(` | 100 | 772 | 271 | 1,143 | 5,110 | 4,879 | 1,289 | 11,278 |
| ... argument looks numeric | 7 | 120 | 6 | 133 | 266 | 490 | 43 | 799 |
| `string.format` calls (literal format) | 2 | 208 | 8 | 218 | 207 | 681 | 64 | 952 |
| ... `%s` / `%d` `%i` `%u` / `%f` `%g` specs | 1 / 0 / 0 | 188 / 151 / 113 | 0 / 8 / 0 | 189 / 159 / 113 | 78 / 45 / 138 | 486 / 364 / 360 | 75 / 76 / 44 | 639 / 485 / 542 |
| `..` operators | 565 | 4,497 | 792 | 5,854 | 6,049 | 11,724 | 2,828 | 20,601 |
| ... an operand looks numeric (literal, parenthesised arithmetic) | 9 | 48 | 3 | 60 | 56 | 87 | 53 | 196 |
| `%` operators | 4 | 55 | 2 | 61 | 215 | 243 | 38 | 496 |
| ... only compared with 0 (sign-safe) | 1 | 7 | 1 | 9 | 36 | 57 | 8 | 101 |
| ... left side may be negative | 2 | 5 | 0 | 7 | 24 | 41 | 1 | 66 |
| `#` operators | 119 | 1,022 | 132 | 1,273 | 3,134 | 2,736 | 574 | 6,444 |
| `nil` element inside a table constructor | 0 | 3 | 0 | 3 | 5 | 13 | 0 | 18 |
| files with both `#` and `t[expr] = nil` (non-string index) | 4 | 20 | 1 | 25 | 71 | 119 | 26 | 216 |
| `string.len/sub/byte/upper/lower/char/reverse` | 33 | 248 | 7 | 288 | 301 | 469 | 34 | 804 |
| ... on a line that also names a text source (`getText`, `getName`, ...) | 2 | 56 | 2 | 60 | 8 | 7 | 0 | 15 |
| files with a non-ASCII string literal | 0 | 0 | 0 | 0 | 42 | 17 | 6 | 65 |
| `os.` uses (time, date, clock, difftime) | 0 | 1 | 0 | 1 | 54 | 51 | 6 | 111 |
| `io.` uses | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `debug.` uses | 0 | 0 | 0 | 0 | 4 | 2 | 1 | 7 |
| `load`, `loadfile`, `dofile`, `xpcall` / `loadstring` / `setfenv`, `getfenv` | 0 | 0 | 0 | 0 | 2 / 3 / 3 | 0 | 0 | 2 / 3 / 3 |
| `coroutine.` uses | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 4 |
| `math.random` | 0 | 0 | 0 | 0 | 7 | 0 | 1 | 8 |
| numeric literal with an `f`/`d` suffix | 1 | 0 | 0 | 1 | 1 | 2 | 0 | 3 |
| `goto`, `table.getn/maxn/foreach` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

Items (of the 224 with Lua): 137 contain at least one order-visible `pairs` loop, 44 a first-match loop, 43 a file
with `#` and nil index assignment, 33 a `tostring` of a numeric-looking expression, 29 a float `string.format`, 25 a
`%s` format, 24 a numeric-looking concatenation, 15 a possibly-negative `%`, 7 `os.time`, 2 `os.clock` (absent in
the game's VM, so it raises there), 4 `math.random` (absent in the game's VM), 3 `next` (absent), 1 `load` (absent).

Reading the table:

- Order matters in real code. About 27% of shipped `pairs` loops (168 of 622) do something whose result shows the
  order, and another 11% pick the first match. The shipped client builds context menus and lists in `pairs` order
  in 43 places; with hash order those entries come out in an order the game never shows. That is player-visible,
  not analysis-only.
- Number text matters less than order. `tostring`, `..` and `%s` of a non-integral or huge number is where Java style
  and `%.14g` differ; the scan cannot know the types, so 133 shipped `tostring` calls and 60 `..` uses have a
  numeric-looking operand and the rest are unknown. Integers below 1e14 print identically in both styles.
- `%` with a negative operand: 7 candidate sites in shipped code, 66 in mods. Small.
- `#` on tables with holes, strings as Unicode, `io`, `load`, `coroutine`, `goto`: negligible in shipped code. Mods
  use `os.time`, `math.random` and `next` a little; those calls raise in the game's VM too (or work differently).
- Shipped Lua has no non-ASCII string literals; translated text reaches it through the engine. String-length
  and substring calls on engine text exist (60 sites) but whether the text is non-ASCII at run time is not
  knowable statically.

Heuristics and limits, plainly:

- No type information. "Order-visible" is a body-shape test (calls like `table.insert`, `addOption`, `print`,
  `ZombRand`, `x = x ..`, `t[#t+1] =`), not a proof. A list appended to may be sorted later (the "followed by sort"
  row counts the obvious case), or the table may be an array that iterates in index order on every VM. I read 10
  random shipped hits by hand: all 10 had a real order-visible effect, and by a quick reading 6 of the 10 iterate
  string-keyed data and 4 iterate arrays or something I could not tell. So expect roughly half of "order-visible"
  loops to be on string-keyed tables, not all of them.
- "String-keyed literal" only recognises a name assigned a constructor with `name = ...` entries in the same file; it
  misses tables filled by assignments or built in another file. It undercounts.
- `random` (234 client loops in mods) is dominated by a few items.
- `%` negativity is a name and shape guess; "sign-safe" is the `== 0` / `~= 0` idiom only.
- `package` inside `lib_package.*` in the raw JSON is a local variable named `package` in `LuaNet`, not the library.
- `next` is counted by name; two shipped hits may be a local called `next`.
- Strings and comments are removed before counting, so format specs are read from literal formats only.

## 2. Dynamic differential evidence

### Method

`lua-load-spike --trace` (new) loads the shipped Lua in the stub environment of spike 2.2 and records, in order: the
start of each file (F), every read of an engine global (G), every member read on a stub (I), every call on a stub
with its arguments rendered (C; tables as key counts, functions as source position, stubs by path), every write to a
Lua global (W), every `pairs` call on a table of two or more entries with a digest of the key order it saw (P), and,
at the end, the final contents of all 1,488 Lua-defined globals with keys sorted (so hash order cannot show), plus
the load outcome per file (R). `Events.<name>.Add(fn)` is a call on a stub, so the order of event registrations is in
the C lines. Context "all" (shared, client, server, which is what single player loads); the client-only and
server-only contexts agree with it.

Builds compared (all from the same sources and load order):

| Build | What |
|---|---|
| `lua51` | mlua vendored Lua 5.1.5, stock |
| `luajit` | mlua vendored LuaJIT (5.1 mode) |
| `ordered` | Lua 5.1.5 plus only patch 0001 (insertion-ordered tables) |
| `all` | Lua 5.1.5 plus patches 0001 to 0004 |

The "force insertion order" build is not a Lua-level wrapper: constructors and `rawset` cannot be intercepted from
Lua, so the cheap route was a real patch to the interpreter's table code (section 3). Noise floor first: each build
was run twice.

### Results

| Comparison | Files with different effect sequence | `pairs` calls (>= 2 entries) with a different key order | Final globals that differ | File outcomes that differ |
|---|---|---|---|---|
| `lua51` vs `lua51` (2 runs) | 0 of 1,395 | 0 of 2,833 | 0 of 1,488 | 0 |
| `luajit` vs `luajit` (2 runs) | 1 | 2,589 | 1 | 0 |
| `lua51` vs `luajit` | 2 | 2,604 | 1 (+1 only in one) | 1 |
| `lua51` vs `ordered` | 1 | 2,596 (92%) | 1 | 0 |
| `luajit` vs `ordered` | 2 | 2,569 | 2 (+1 only in one) | 1 |
| `ordered` vs `all` | 1 | 0 | 1 | 1 |

Stock 5.1 is deterministic from run to run; LuaJIT is not (its string hashing varies per run, so its order changes
between two runs of the same binary, and one file's call order changed between them). Of the 2,833 `pairs` calls, 2,661
iterate two or more string keys.

Classification of every observable difference (there are only these):

1. `server/Map/MapObjects/MOFarming.lua`, same effects in a different order (stock vs ordered, and LuaJIT noise).
   A loop over the crop table registers `MapObjects.OnNewWithSprite` / `OnLoadWithSprite` handlers sprite by
   sprite. The set of calls is identical; their order differs. **Benign unless two handlers share a sprite and
   priority**: then handler call order would change. The insertion-ordered build gives the game's order.
2. The global `forageSystem` (a table of about 6,500 entries, built from `client/Foraging/*`): 12 numbers differ,
   all in one definition (`xp` 30 vs 20 and the zone weights 3 vs 7 across 10 zone entries). The same definition is
   written more than once and the last write wins, and which write is last depends on `pairs` order. **Order-
   dependent behaviour in the shipped data.** With stock 5.1 the player would get different foraging XP and spawn
   weights from the game's. Which value the real game uses was not observed (the file is client-only and the
   dedicated server does not load it); the insertion-ordered answer is the one that follows the game's rule.
3. `client/Foraging/ISZoneDisplay.lua` fails to compile on LuaJIT only (unknown escape); already known (spike 2.5).
4. `shared/Fluids/ISFluidEmptyAction.lua` fails to compile on every stock build and loads with patch 0004 (the
   numeric-suffix rule); already known, and it is why `ordered` vs `all` shows one file and one global.

So: 2,596 key-order differences became 2 behavioural differences at load time, one of them in game data.

What this does and does not show. It measures the load phase against a stub engine: top-level code of every file,
with all engine calls answered by stubs. Almost all `pairs` loops sit inside functions that run later (menus,
events, timed actions) and are not exercised; the static scan (section 1) says those are where order shows. A
second phase that fires registered handlers with stub arguments would measure that; it was not built. The
conclusion that stands is narrow: **load-time behaviour does not need insertion order to start; run-time UI and
data-merge behaviour probably do.** Mods were not run in the differential (they need their own load order and
dependencies); the static scan stands in for them.

## 3. Prototype: the interpreter patch series (answers to "how would patches work")

Four patches against Lua 5.1.5 as shipped in the `lua-src` crate (version 551.0.2), one behaviour each:

| Patch | Files | Added / removed lines | What it does |
|---|---|---|---|
| `0001-ordered-tables.patch` | `ltable.c`, `lobject.h` | 73 / 36 | Each hash node gets prev and next links in insertion order; a table keeps head and tail. `luaH_next` walks the array part by index, then the hash part along the links. A deleted key that is assigned again moves to the end; overwriting keeps the place. On rehash the old chain is re-inserted in order. The array part is unchanged. |
| `0002-number-text.patch` | `luaconf.h`, `lobject.c` | 51 / 1 | `lua_number2str` calls a new function: integral values below 1e14 print without a fraction, others as the shortest text that reads back (up to 17 digits), decimal for 1e-3 to 1e7, otherwise `d.dddE<exp>`; `inf`, `-inf`, `nan`. Reaches `tostring`, `..`, `%s` and `table.concat` because 5.1 funnels all of them through one macro. |
| `0003-java-modulo.patch` | `luaconf.h` | 1 / 1 | `luai_nummod` becomes C `fmod` (sign of the dividend). Constant folding uses the same macro. |
| `0004-number-suffix.patch` | `llex.c` | 6 / 0 | A trailing `f`, `F`, `d` or `D` on a decimal number is dropped before conversion; hex literals are left alone. |

Total: 131 added, 38 removed, 5 files, of about 13,000 lines of Lua C source (8,400 core). Files:
`spikes/lua-load/patches/`. Build: `patches/build-variant.sh <name> <patch files...>` copies the `lua-src` crate from
the cargo registry to `.local/spikes/lua-load/lua-src-<name>`, applies the patches with `patch -p1`, and builds the
spike with `--config 'patch.crates-io.lua-src.path="..."'`. It needs no change to any `Cargo.toml`.

### Effect on the 770-probe battery (751 comparable; lenient / agreeing with the game)

Each patch alone against stock, then cumulative (`probe_patch_matrix.py`; the stock-vs-patched flips were checked
probe by probe: no probe that matched stops matching in any column).

| Group | Probes | Stock 5.1 | +0001 order | +0002 number text | +0003 `%` | +0004 suffix | all four | + game `stdlib.lua` | + surface shim |
|---|---|---|---|---|---|---|---|---|---|
| number to string | 121 | 66 | 66 | 111 | 68 | 66 | 113 | 113 | 113 |
| string to number, coercion | 48 | 43 | 43 | 45 | 43 | 43 | 45 | 45 | 45 |
| format and tostring | 91 | 72 | 72 | 75 | 72 | 72 | 75 | 75 | 75 |
| table iteration order | 25 | 5 | 18 | 5 | 5 | 5 | 18 | 18 | 20 |
| table length, insert, remove, select, unpack | 41 | 27 | 27 | 27 | 27 | 27 | 27 | 27 | 30 |
| table.sort | 13 | 6 | 6 | 6 | 6 | 6 | 6 | 12 | 12 |
| string library and patterns | 63 | 51 | 52 | 51 | 51 | 51 | 52 | 55 | 55 |
| math | 34 | 15 | 15 | 20 | 15 | 15 | 20 | 21 | 28 |
| globals and libraries | 150 | 81 | 81 | 81 | 81 | 81 | 81 | 81 | 141 |
| syntax | 81 | 72 | 72 | 73 | 72 | 79 | 80 | 80 | 80 |
| metatables | 30 | 24 | 24 | 24 | 24 | 24 | 24 | 24 | 25 |
| errors, coroutines, closures, load | 52 | 32 | 32 | 32 | 32 | 33 | 33 | 35 | 40 |
| other | 2 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| **all, lenient** | 751 | 495 | 509 | 551 | 497 | 503 | 575 | 587 | **665** |
| all, strict (exact text) | 751 | 450 | 464 | 506 | 452 | 458 | 530 | 542 | 602 |

Per piece, probes gained: order patch +14, number text +56, `%` +2, suffix +8, the game's `stdlib.lua` +12 (the
lenient total with stock + stdlib alone is 507), library-surface shim +78. All together 170 more than stock.

The surface shim (`src/surface_shim.lua.in`, 27 lines of Lua run once at VM start, spike code) removes `io`, `debug`,
`package`, `module`, `load`, `loadfile`, `dofile`, `next`, `xpcall`, the unsupported `os` functions, `math.random`
and `randomseed`, `math.mod`, `table.getn/maxn/foreach/foreachi/setn`, `string.gfind/dump`, and adds simple
stand-ins for the Java-side members (`string.split/trim/contains`, `table.isempty/newarray/wipe`, `math.clamp/sign`),
so those checks pass; their real behaviour belongs to the API surface list and is not claimed here.

Order patch, in detail: all 17 probes whose keys are strings, booleans or floats match, including delete-and-readd,
overwrite, 72 pseudo-random keys, clear-during-traversal. The 4 order probes it misses are integer keys inserted out
of order (assigned 5..1, 3,1,2, 300 descending, and one mixed): the stock array part keeps integers in index order,
the game keeps insertion order. The two `next` probes are the game's missing `next`. Fix if wanted: leave the array
part off for tables whose integer keys arrive out of order, or put integer keys in the chain too (every integer key then
needs a chain node; slower arrays). A randomised model check (`patches/ordered_tables_test.lua.in`: 4,800 comparisons,
random insert, delete, re-add, overwrite, forced `collectgarbage()`) passes on the patched build and fails on stock.

### What the remaining 86 probes are (not yet patched)

| Count | Group | What |
|---|---|---|
| 16 | format and tostring | `%d` of values beyond 2^53 (Java long conversion), `%x` of negatives (32-bit), `%.2f` rounding, `%.20f` zero padding, `%f` of infinity sign, `%q` escapes, `%s` and embedded NUL, `__tostring` returning a number |
| 12 | errors, coroutines | `error` with non-string values, `xpcall` (absent), recursion limit, stack-overflow behaviour, the game's own coroutine defects (do not copy) |
| 11 | table length etc. | `#` with holes (needs the game's rule: count from 1 to the first nil), `unpack` with holes, `select` edge cases, `table.insert` argument checks |
| 9 | globals and libraries | misc members not in the shim list |
| 8 | number to string | address formats of `tostring(table)` etc. (`table 0x...{  }`), 4.9E-324 (the game prints the old Java form), the sign of `1/-0` |
| 8 | string library | Unicode strings (`#`, `byte`, `upper`), `find` init, `gsub` with false/table results, `char(256)` |
| 6 | math | last digit of `sin`, `cos`, `tan`, `exp`, `log`, `atan` (Java `StrictMath` vs C libm) |
| 5 | table iteration order | the 4 integer-order cases and one mixed |
| 5 | metatables | `nan` and `nil` as keys do not raise in the game, `getmetatable` of a number |
| 3 | coercion | `tonumber('0x10')` is nil in the game (hex strings are not numbers) |
| 3 | other | shebang, etc. |

Most of these are low-visibility. The ones a mod author would notice: Unicode strings, `#` with holes, `tonumber` of
hex strings, `%d`/`%x` of extreme values.

### Cost measurements (this machine, load average about 7 from other processes, so only large differences count)

Micro benchmarks (`--bench`, our own snippets, best of 10 runs, milliseconds):

| Case | Stock 5.1 | `ordered` | ordered / stock | all four | LuaJIT |
|---|---|---|---|---|---|
| array fill and sum, 1e6 x3 | 30 | 35 | 1.16 | 34 | 3 |
| `table.insert` 1e6 | 42 | 44 | 1.05 | 43 | 2 |
| string keys: fill 200k + lookups x5 | 249 | 368 | 1.48 | 251 | 46 |
| 300k small objects `{x=,y=,z=}` | 35 | 40 | 1.14 | 40 | 16 |
| `pairs` over 100k string keys x10 | 51 | 45 | 0.88 | 49 | 7 |
| `ipairs` over 1e6 x5 | 68 | 69 | 1.01 | 70 | 3 |
| delete and re-insert 200k keys x5 | 31 | 31 | 0.99 | 30 | 20 |
| `tostring` of 300k fractions | 67 | 68 | 1.00 | 294 | 28 |
| method calls 3e6 | 52 | 53 | 1.03 | 52 | 1 |

Memory (`collectgarbage("count")`): 100k tables of four string fields 23.9 MB stock, 31.7 MB patched (+33%); one table
with 100k string keys 10.4 MB, 12.4 MB (+20%). A hash node grows from 40 to 56 bytes (two pointers) and a table by
16 bytes. The slow case is mine to fix: the number-text function finds the shortest text by trying 1 to 17 digits with
`sprintf` and `strtod` (4.4x slower on fractions; integers take a fast path and are unaffected). A Ryu or Grisu routine
removes that. LuaJIT's numbers here are only a hint: its loops are compiled and some micro cases are optimised away;
the shipped Lua is mostly UI and event glue, not hot loops. Per-tick Lua cost is still unmeasured.

## 4. Option (a): stock Lua 5.1 with patches and shims, costed

### What the work is

| Piece | Where | Size | State |
|---|---|---|---|
| Insertion-ordered tables | patch `ltable.c`, `lobject.h` | 73 lines | prototyped, tested |
| Java-style number text | patch `luaconf.h`, `lobject.c` | 51 lines | prototyped (slow path to fix) |
| Java `%` | patch `luaconf.h` | 1 line | prototyped |
| Numeric suffix | patch `llex.c` | 6 lines | prototyped |
| Run the game's `stdlib.lua` first | Rust host | ~20 lines, plus `table.pairs` / `table.ipairs` provided by the engine | tested in the spike |
| Library surface | Lua or Rust at VM start | ~30 lines of Lua plus the Java-side members (API list) | prototyped |
| `require` rules (warn and return, case-insensitive, name forms, sorted load order, no re-run) | Rust host | ~100 lines | partly in the spike (it still raises) |
| `tonumber` of hex strings, `%d`/`%x` edge cases, `tostring` of tables and functions | patch `lobject.c`, `lstrlib.c`, `lbaselib.c` | est. 50 to 100 lines | not done |
| `#` with holes | patch `ltable.c`, `lvm.c` | est. 20 to 60 lines | not done; naive first-nil scan makes `t[#t+1] = x` quadratic, so it needs a cached length |
| Unicode strings (length, `sub`, `byte`, `upper`, patterns over code points) | patch `lstrlib.c`, `lvm.c`; or a wrapper layer | est. 300 to 600 lines | not done; the open design question; `#s` would cost O(n) unless cached |
| Last digit of `sin` etc. | link a fdlibm port | small | optional |

### The patch workflow the owner asked about

- **Source of truth**: a pinned Lua 5.1.5 (the `lua-src` crate bundles it, version recorded in `Cargo.lock`) plus a
  numbered patch series in the repository, one file per behaviour (as in `spikes/lua-load/patches/`). Any patch can be
  dropped by removing one file; a build script or `cargo xtask` applies the series to a fresh copy and builds. The
  patches carry the Lua copyright notice (MIT, [lua.org licence](https://www.lua.org/license.html)); the repository
  would need a notices entry once they leave the spike.
- **Building through `mlua`**: `mlua`'s `vendored` feature builds Lua from the `lua-src` crate, whose source directory is
  fixed inside the crate (no environment override), per its
  [source](https://raw.githubusercontent.com/mlua-rs/lua-src-rs/main/src/lib.rs). Two routes work. (1) Cargo's
  `[patch.crates-io] lua-src = { path = "..." }` pointing at a copy with the series applied. **Verified here** (via the
  command-line form, with the stock `mlua` 0.12.2 and `mlua-sys` 0.13.0 and no change to them); `mlua` documents neither
  this nor any other way to swap sources, so it rests on Cargo semantics. (2) Build the patched Lua as a static library and link it without
  `vendored` using `LUA_LIB`, `LUA_LIB_NAME`, `LUA_LINK=static` ([mlua README](https://github.com/mlua-rs/mlua),
  `mlua-sys/build/find_normal.rs`); documented, not tried. `mlua` only uses the public C API, so changes inside
  `ltable.c` do not touch its assumptions; changes to `TValue` or API signatures would. Every probe and file load in
  this note ran through `mlua` on the patched interpreter, including `lua_next` from Rust.
- **Regenerate and rebase**: Lua 5.1.5 is the final 5.1 release (2012); the C source does not move, so rebasing is
  rare. If a patch fails, fix it in a work tree and re-emit with `diff -u`. A CI step builds base + series and
  compares with any checked-in vendored tree.
- **Test each patch**: the 770-probe battery gives pass or fail per behaviour (the matrix above is produced by
  `probe_patch_matrix.py`); `ordered_tables_test.lua.in` checks the table patch against a model; the trace diff gives
  an end-to-end check on the shipped Lua; a new probe is added with each patch. Each patch is judged by "flips to
  match" and "no flip to mismatch".
- **Maintenance cost**: small and local. The risk is not rebasing but *completeness*: behaviours of the game's VM we
  never probed. The battery runs in 22 s and grows cheaply.
- **Performance**: ordered tables cost up to 1.5x on string-key-heavy building, little elsewhere, plus 20% to 33%
  memory on tables; number text costs nothing on integers once the formatter is replaced. Stock 5.1 remains a very fast
  interpreter (about 1.7x to 3x faster than the Rust port in option (b) on its own published numbers). LuaJIT is not
  patchable at this cost and stays a measured-only candidate (the trace shows it is not even run-to-run deterministic).
- **Security and safety**: C code in the process; the patches are small and covered by the probes, but a bug in them is
  memory-unsafe. `mlua` keeps the Rust side safe.

### Hybrid versus full insertion order

The prototype iterates the array part by index and then the hash in insertion order. That matches the game for every
probe with non-integer keys and for arrays filled in order, which is nearly all code. It differs where integer keys
are inserted out of order (4 of 25 order probes). A full-insertion-order table would need integer keys in the chain
or a flag that disables the array part for such tables. Whether any shipped code depends on that is unknown; the
dynamic trace found no load-time case.

## 5. Option (b): a Lua VM written in Rust, costed

### Scope

Parser and bytecode compiler (or a tree walker), the VM loop with metatables and varargs, a garbage collector or
reference counting with cycle handling, string interning, the standard library the game uses (base, string with Lua
patterns and `format`, table, math, os subset, coroutine), coroutines (the game's own are defective, but mods expect
them), the Java-side members, error and traceback handling, and the embedding API (a Rust equivalent of `mlua`'s
userdata with generational handles for roughly 1,000 exposed classes; this last part is needed under (a) too).
The game's semantics are native choices rather than patches: insertion-ordered tables, Java number text, Java `%`,
Unicode strings, `#` rule.

Size of the thing it replaces: PUC Lua 5.1.5 is about 8,400 lines of C core and 4,600 lines of libraries (counted
here from the `lua-src` copy). A Rust VM of the same shape is 12k to 20k lines. My estimate, not a measurement: adopting an
existing 5.1 port and changing its table, number and string code is one to three months of focused work to reach the
probe results above, then the long tail of bugs; writing from scratch is several months to a year. The two data points
found: `rilua` went from repo creation (2026-02-07) to passing the official 5.1 tests in about eight months; `omniLua`
claims about two months with AI assistance for a 5.4 port. Both are one project's claims from public READMEs.

### Existing Rust implementations (public sources, checked 2026-11-03; details in the next table)

| Project | Licence | Target | Maturity | Fit |
|---|---|---|---|---|
| [rilua](https://github.com/wowemulation-dev/rilua) | Apache-2.0 (GitHub API) | Lua 5.1.1, WoW dialect | 46 stars, created 2026-02-07, last push 2026-10-03; all 9 standard libraries; passes the 23 official 5.1.1 tests; coroutines, `__gc`, weak tables; arena GC; no `unsafe` in VM, GC or compiler; 1.7x slower than PUC 5.1 overall, 1.8x to 3.2x on micro cases ([comparison](https://raw.githubusercontent.com/wowemulation-dev/rilua/main/docs/src/comparison.md)); registered Rust functions must be plain `fn` pointers (no capturing closures); smaller API than `mlua` | The best starting point: right language version, safe, replaceable table module. Young and single-vendor. |
| [piccolo](https://github.com/kyren/piccolo) | CC0 or MIT | "some version of PUC Lua", closer to 5.3/5.4 | 2,155 stars; last push 2025-07; README: experimental, stdlib "sparsely implemented", no `__gc`, no weak tables, "sorely needs optimization"; stackless coroutines with fuel limits; table order explicitly not matching PUC | Good embedding and sandbox design, wrong dialect, thin stdlib (no Lua patterns). Poor base. |
| [omniLua](https://github.com/ianm199/omnilua) | MIT | port of 5.4.7 with a 5.1 mode | created 2026-05, 41 stars; README: AI-assisted port; about 1.4x PUC speed; 5.4 suite passes, 5.1 conformance unverified | Fast, but 5.1 is a mode on a 5.4 core and very new. |
| [Rulua](https://github.com/DaragonTech/Rulua) | MIT or Apache-2.0 | 5.1 over rilua 0.1.24 | 6 stars; exposes the 5.1 C API; 1.5x to 2.4x slower than C | Shows rilua can be pushed toward drop-in; not needed. |
| [hematita](https://github.com/danii/hematita) | GPL-3.0 | unclear | last push 2022 | Not suitable (licence, state). |
| [full_moon](https://github.com/Kampfkarren/full-moon) | MPL-2.0 | parses 5.1 to 5.4, Luau | v3.0.0 | A parser only; possibly a front end. |
| [lunify](https://github.com/vE5li/lunify) | MIT | bytecode converter | v2.0.0 | Not a VM. |

Source for the table: a web survey made for this note (project READMEs, GitHub and crates.io APIs; rilua's licence and
comparison page re-checked by hand, the other rows rest on the survey and are marked unverified beyond it). No Rust
port of the Luau VM exists; the Luau crates embed the C++.

### Licences

- Lua 5.1: MIT; modifying and linking statically into a private project is allowed with the notice kept
  ([lua.org/license.html](https://www.lua.org/license.html)). `mlua`: MIT. `lua-src`: MIT.
- Kahlua (the public Java Lua VM that the game's VM descends from): MIT, stated in the READMEs of
  [krka/kahlua2](https://github.com/krka/kahlua2) and [krka/kahlua](https://github.com/krka/kahlua) ("the same as standard
  Lua"). The game uses a modified Kahlua per community guides such as
  [FWolfe's modding guide](https://github.com/FWolfe/Zomboid-Modding-Guide/blob/master/api/README.md) and the
  [PZwiki Lua (API)](https://pzwiki.net/wiki/Lua_(API)) page (the wiki page could not be fetched; only its search
  snippet was read). The game's own modifications are not public; nothing from them was used. Reading the public Kahlua
  source for ideas would be a licence-clean act but it is not needed for (a) and was not done.
- If we ever import a Rust VM or Lua patches into the repository: notices entry and licence files (MIT/Apache-2.0
  both permit it).

## 5b. Bridge requirements (from the PZwiki "Lua (API)" page, see [lua](../../design/lua.md), "Bridge semantics")

The wiki facts that constrain any VM: Java objects are links, not tables; instance calls `obj:method()`, static calls
`Class.method()`, static fields in a global named like the class, global functions from one holder, `Class.new(args)`,
nested classes `Outer.Inner`; mods hook a class by editing `__classmetatables[Class.class].__index` (0 uses in
shipped Lua, 77 uses in 4 of 233 installed items); instance getter and setter call sites number 73,114 in 1,129
shipped files and 111,834 in 207 items; the Lua state is rebuilt at launch, on leaving a save and on debug reload;
the instance-field reflection helpers are debug-only since 42.15.0 (2 shipped files, 5 items). Measured in the spike
(`--bench`, `bridge` lines, stock Lua 5.1 through `mlua`, ns per call including loop overhead, best of 5):

| Operation | Lua 5.1 + mlua | LuaJIT + mlua |
|---|---|---|
| userdata getter `obj:getX()` | 31 to 33 | 28 |
| userdata setter `obj:setX(i)` | 32 | 27 |
| userdata method returning a string | 41 to 44 | 39 |
| host global function `getTick()` | 16 | 13 |
| plain Lua method on a table | 13 | (compiled away) |
| userdata getter when the class's method table is an ordinary Lua table | 29.5 | 23 |
| create and drop a VM with all libraries | 24.5 microseconds | 31 microseconds |

| Requirement | (a) patched Lua 5.1 through `mlua` | (b) Rust VM (rilua as the example) |
|---|---|---|
| 1. Objects as userdata with method tables, instance and static calls, `Class.new`, nested classes, globals | Supported: `mlua` userdata with generational handles inside; static fields and nested classes are plain Lua tables the host creates. Pure host work, same list under both options. | Same host work. rilua's registered functions must be plain `fn` pointers, not capturing closures, so engine state must be reached through a global or a context argument; its API is smaller than `mlua`'s. |
| 2. Hooking by editing a class's method table | **Works, tested.** `mlua` protects `getmetatable(ud)` (`__metatable` is restricted), so the default userdata is not hookable. Registering the class's `__index` as an ordinary Lua table of host functions (`add_meta_field_with`) and publishing that table in a global (`__classmetatables[...]` shape) makes `old = T.getX; T.getX = function(...) return old(...) end` work, and Lua-side hooks do not run when Rust calls its own code, as the wiki describes. Dispatch is as fast as the default (29.5 vs 33 ns). | Nothing built in; a VM we own can make this native, but must still be written. |
| 3. Cost of crossing the bridge | About 2.3x a plain Lua method call (31 vs 13 ns), driven by argument conversion and borrow checks in `mlua`; a raw `lua_CFunction` binding with a handle table should approach the host-function figure (16 ns). At 100,000 calls per frame this is about 3 ms, so the bridge matters more than table iteration speed, as the wiki says, and its optimisation is independent of the VM choice. | Unknown: no measurement made. rilua is 1.8x to 3.2x slower than C Lua on pure Lua micro cases; call-heavy code is its weakest case (closure calls 3.2x) and the native-call path is unpublished. A VM we write could make method dispatch very cheap, but that is a design and a schedule risk. |
| 4. Cheap create and destroy | 25 microseconds for the VM itself; loading the shipped Lua (about 0.2 s in this spike) and `stdlib.lua` dominates a reload. The patched build creates a VM in the same time. Stale references from the engine into old Lua values are avoided by keeping only registry-free handles (a generation number per engine object) and by dropping the `Lua` value, which `mlua` supports. | Not measured; a safe-Rust VM with arena GC should be comparable, rilua uses generational indices for exactly this reason. |
| 5. Instance-field reflection helpers (debug only) | Host functions that exist only when a debug flag is set: trivial. | Same. |

Consequence for the choice: all five bridge requirements are host work that is the same under both options, except
that requirement 2 is already shown to work on (a), and requirement 3's cost sits in the binding layer rather than
in the VM loop. The bridge does not favour (b) on present evidence.

## 6. Side by side

| | (a) Lua 5.1.5 + patches + shims | (b) Rust VM |
|---|---|---|
| Time to the probe level reached here | done in a day (88.5% lenient) | weeks to months |
| Table order, number text, `%`, suffix | 4 small patches, tested | native, by design |
| Unicode strings, `#` with holes | est. 300 to 700 C lines; or leave as known gaps | native, if designed in |
| Interpreter speed | stock 5.1 speed (C interpreter), ordered tables up to 1.5x on string-key building | 1.7x to 3x slower on rilua's numbers |
| Memory | +20% to +33% on tables | depends on design |
| Safety | C in process; patches small, tested | safe Rust possible (rilua has none in the VM) |
| Maintenance | patch series, rebase rarely (5.1.5 is final) | whole VM is ours |
| Embedding API for ~1,000 classes | `mlua` userdata (mature); class method tables hookable from Lua (tested, section 5b) | to be built or `mlua`-like API of the chosen VM (smaller; rilua: no capturing closures) |
| VM create and destroy | 25 microseconds | not measured |
| Sandbox limits (fuel, memory) | hook-based (used in the spike) | native possible (piccolo style) |
| Risk | undiscovered semantic gaps (same for b) | project maturity and schedule; performance of interpreter |
| Reversibility | high: shipped Lua, API list and probes are VM-independent | same |

## 7. Recommendation (for the owner to accept or reject)

**Take (a), staged, and keep (b) available by discipline rather than by work.**

1. Stage 1 (now): adopt Lua 5.1.5 with the patch series in `spikes/lua-load/patches/` as `pz-lua`'s base: promote the
   four patches, replace the number formatter with a fast shortest-digits routine, add patches for `tonumber` hex, `%d`/`%x`
   edge cases and the `tostring` forms, and run the game's `stdlib.lua` plus the surface shim at VM start. The `require`
   rules and load order live in the Rust host. Target: 700+ of 751 probes with zero regressions.
2. Stage 2: decide `#` with holes (cached length) and Unicode strings after a second dynamic phase (fire the registered
   handlers with stub arguments) and a read of the mod list for what actually reaches those paths. Pure-ASCII text, which is
   most of the shipped Lua's strings, is unaffected.
3. Keep the VM interface narrow: the Lua boundary in Rust goes through one wrapper type; the compat suite
   (shipped load, 770 probes, trace diff, mod list) is the contract. Then replacing the VM is a re-run of the contract,
   not a rewrite.
4. Triggers to open (b) (any one, measured): (i) the Unicode or `#` patches prove brittle or slow; (ii) per-tick Lua
   cost at real load is dominated by interpreter speed and a safe-Rust or compiled VM would beat the patched C one (needs
   the handler-heavy benchmark that does not exist yet); (iii) a security or sandbox requirement that fuel limits in a C
   VM cannot meet; (iv) the patch count passes about ten with growing interactions; (v) `rilua` or a similar port reaches
   probe parity with an ordered-table swap in a short experiment (a two-week spike would show it).

Why not (b) first: the measured gap that (b) closes is small (13% of the battery after stage 1, mostly extreme-value
edges and the game's own defects) and the dynamic evidence says load behaviour is robust to ordering; the price
is months and a slower interpreter. Why not stock Lua with no patches: order is visible in 168 shipped loops, 43 of them
building menus, and one shipped data table (foraging) changes with order.

## 8. Open risks and what was not done

- **Run-time order sensitivity is unmeasured.** Only the load phase was traced. The handler phase needs stub
  arguments with realistic shapes; the engine API list (step 3) is a prerequisite.
- **The game's rule for the foraging merge was not observed**: the file is client-only. A client oracle run would confirm
  that insertion order gives the right numbers; the Xvfb client path is still blocked on the terms-of-service dialog.
- **Static heuristics are candidate counts.** Half of the "order-visible" loops may be on arrays. Mod counts include
  items we cannot say are popular.
- **Only the dedicated server's VM was probed** (spike 2.5). The client VM is assumed to be the same interpreter.
- **Unicode strings** have no design yet: the game's string model (UTF-16 in Java) versus UTF-8 bytes in a C Lua. Needs
  a decision before patching.
- **Hybrid order differs from the game** for out-of-order integer keys (4 probes).
- **The number formatter reproduces `Double.toString` shortest-digit output** except for the old-JDK form of some
  denormals (4.9E-324) and the `-0`/`1/-0` cases; verified on the battery only.
- **Patch correctness rests on tests I wrote**; a table bug would be a memory-safety bug. A longer randomised run
  with a sanitiser build (`-fsanitize=address`) was not done.
- **Rust-VM facts are from public READMEs** and one survey; none of the Rust VMs was built or run here. rilua's speed
  numbers are the project's own, on a different CPU.
- **LuaJIT** was only a differential baseline; its JIT, `goto`, FFI and per-run hash randomisation would all need
  handling. No per-tick benchmark exists for any VM.
- **Mods in the differential**: not run; the 233 installed items stand in only through the static scan.
- The performance numbers were taken on a loaded machine (load average about 7); read only the big ratios.

## Reproduce

    # static scan (about 13 s)
    python3 -I spikes/lua-load/analysis/scan_lua_usage.py .local/spikes/lua-load \
        shipped=.local/oracle-install/media/lua mods=$HOME/.local/share/Steam/steamapps/workshop/content/108600
    # patched builds (each about 5 s after the first)
    cd spikes/lua-load
    patches/build-variant.sh ordered 0001-ordered-tables.patch
    patches/build-variant.sh all 0001-ordered-tables.patch 0002-number-text.patch 0003-java-modulo.patch 0004-number-suffix.patch
    # traces, tests, benchmark, probe matrix
    ../../.local/spikes/lua-load/target-ordered/release/lua-load-spike ../.. --trace          # LUA_TRACE_TAG=_r2 for a second run
    python3 -I analysis/trace_diff.py ../../.local/spikes/lua-load/trace_lua51_all.txt ../../.local/spikes/lua-load/trace_ordered_all.txt --sites
    ../../.local/spikes/lua-load/target-ordered/release/lua-load-spike ../.. --eval patches/ordered_tables_test.lua.in
    ./target/release/lua-load-spike ../.. --bench
    python3 -I analysis/probe_patch_matrix.py ../.. lua51 ordered num mod suffix all lua51_stdlib all_stdlib all_surface

(The stock build for the first column is `cargo build --release --features lua51`; the LuaJIT build used
`CARGO_TARGET_DIR` and `--features luajit`. Variant names in the output files come from the build; the spike's
`LUA_VARIANT` build variable sets them.)
