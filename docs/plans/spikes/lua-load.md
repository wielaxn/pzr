# Spike 2.2: Lua load test

Role: implementer. Date: 2026-11-03. Roadmap step 2.2 in [roadmap](../roadmap.md).

Code: `spikes/lua-load/` (standalone Cargo project with its own `[workspace]`, not in the main workspace;
`mlua` 0.12.2 only, vendored VMs). Outputs: `.local/spikes/lua-load/` (not in the repository): per-file results,
API surface lists, stdout summaries. No game text is in the spike or in this note.

Build and run one variant at a time (the VM is chosen at compile time):

    cd spikes/lua-load
    cargo build --release -j 4 --features lua51      # or luajit52, or luajit
    ./target/release/lua-load-spike                   # LUA_LOAD_ORDER=reverse for the order stress run

## What it does

- Finds the install from `.local/config.toml` and reads the `.lua` files in `media/lua/{shared,client,server}`
  (376, 725 and 294 files; non-Lua files such as images, JSON and an IDE file are ignored).
- Runs three contexts, each in a fresh VM: client (shared then client), server (shared then server), and all
  (shared, client, server in one VM, which is what a single-player game does).
- Every file is compiled and run in its own protected call, with compile and run time measured. A 10 second
  instruction-hook limit per file guards against endless loops (never hit).
- Environment: a metatable on `_G` turns every unknown global into a stub; stubs answer indexing, calls and
  arithmetic, and count each use by dotted name. Real pieces: `require`, and `isClient` / `isServer` (both false,
  the single-player answer). Two member names (`Type`, `SuperType`) are absent on stubs, because the game's class
  helpers walk them until nil and an engine class used as a Lua base class would otherwise loop forever.
  Assigning a global from Lua marks it as Lua-defined and removes it from the engine list.
- `require` resolves a module name as a path below the context's roots (no extension), first root wins, loads it
  once, and records a file pulled in by `require` before its turn. A missing module raises an error. A module
  that fails inside `require` is recorded and the requirer continues, so one failure is counted once.

## Load order chosen, and why

Public sources: the PZ wiki Lua pages and a modding gist say shared loads before client, server loads last (in
single player only when a save starts), the game's Lua before mods, and files load alphabetically within a
folder, with `require` as the way to force order.
Sources: https://pzwiki.net/wiki/Lua_(API) , https://pzwiki.net/wiki/Load_order (not fetchable here),
https://gist.github.com/Konijima/7e6bd1adb6f69444e7b620965a611b74 ,
https://theindiestone.com/forums/index.php?%2Ftopic%2F28302-load-files-order%2F= (found by search; not fetched).

Chosen: shared, client, server; within a root, depth-first, entries of each directory sorted by name (ASCII
case-insensitive, then bytewise), subdirectories interleaved with files. The exact comparison the game uses
(case, directories before files, full-path sort) is not documented in the pages I could read: unverified. The
shipped files' own convention agrees: 896 of the 1,395 files call `require` with a path relative to the context
root and no extension; no file uses the `.lua` suffix.

Order sensitivity (stress run, reverse order): 6 more files fail (all under `client/PZAPI/ui`), because they
use a base defined by a file that sorts earlier and they do not `require` it. So alphabetical order is relied on
by shipped code, and any loader must reproduce it for at least that folder. Outcome counts otherwise unchanged.

## Results (context "all", sorted order)

| | Lua 5.1 | LuaJIT (5.1 mode) | LuaJIT + 5.2 compat |
|---|---|---|---|
| files | 1395 | 1395 | 1395 |
| loaded OK | 1370 | 1369 | 1370 |
| syntax errors | 1 | 2 | 2 |
| run-time errors | 24 | 24 | 23 |
| wall time | 233 ms | 179 ms | 172 ms |
| compile sum | 161 ms | 112 ms | 110 ms |

Per context (Lua 5.1): client 1101 files, 1082 OK, 1 syntax, 18 runtime, 164 ms. Server 670 files, 659 OK,
1 syntax, 10 runtime, 74 ms. 137 of the 1,395 files in "all" were first loaded through `require` rather than by
order (120 in client, 23 in server).

Failures, grouped (all variants share these unless noted):

- 1 syntax error everywhere: a numeric literal with a Java-style type suffix, in a file under `shared/Fluids`.
  Stock Lua 5.1 and LuaJIT both reject it. Whether the game's own VM accepts it is unknown; a harness run of
  the stock game (log) would tell. Compat finding either way.
- 1 syntax error only on LuaJIT (both modes): a string with an unknown backslash escape, in a file under
  `client/Foraging`. Stock Lua 5.1 accepts it (keeps the character); LuaJIT rejects. If the game's VM accepts
  it, LuaJIT needs a source fix-up at load (not modifying the file on disk) or a lexer-level workaround.
- 5 missing modules (4 distinct names in the client run, 3 in "all"): names that match no file under any root.
  Two of them point at files whose real location differs (a different subfolder, or in the server root when
  required from client). Likely genuine game load errors; check against the oracle log.
- 2 requires differ from the file's real name only by letter case (a Windows-ism). They resolve here through a
  case-insensitive fallback. On a case-sensitive file system the stock game would fail them unless its own
  resolver is case-insensitive. Open.
- 17 run-time errors (14 numeric `for` limits, 3 `math.max` arguments) were an engine call result used as a
  number: stub artifacts, they disappear once the called function returns a number. A few more are stub artifacts of the same
  kind (call or index on a stub result).
- LuaJIT 5.2 compat vs the other two: one file (a numeric comparison of a number with a stub) loads only in the
  5.2-compat build, because 5.2 semantics call a comparison metamethod for mixed operand types. A stub artifact,
  but it shows the 5.2 mode changes language semantics, not only library additions.

Variant differences, in short: the only file-level difference between Lua 5.1 and LuaJIT is the unknown-escape
syntax error. No file failed on Lua 5.1 that loaded on LuaJIT apart from the stub-artifact comparison above.

## VM behaviour probes (not game code; one fresh VM per variant)

Listed in the stdout summary. Where they differ from stock Lua 5.1:

- LuaJIT: `goto`, binary and `ULL` literals compile; `bit` and `jit` tables exist; `pairs` order differs
  (hash iteration order of string keys is different from stock 5.1; mixed-key order differs too);
  `string.format("%s", t)` honours `__tostring` (stock 5.1 raises an error); `nan` prints without a sign
  (`-nan` on stock 5.1 here); `math.mod`, `string.gfind` absent.
- LuaJIT + 5.2 compat: additionally `table.unpack` exists and `__len` is honoured on tables.
- Both: `unpack`, `loadstring`, `setfenv` exist; `_VERSION` is `Lua 5.1`.
- The game's own VM has not been probed. Table iteration order, number formatting and `string.format("%s")`
  behaviour of the game's VM must be measured on the oracle (open) before choosing on those grounds.

## API surface recorded (load time only)

Context "all": 85 engine global names (52 used as tables, 18 as plain values, 15 called), 895 dotted paths below
them (up to 4 levels), 807 distinct member names (aggregated over all receivers). 46 global names that Lua
itself defines were excluded. Client alone: 70 globals, 682 members. Server alone: 56 globals, 606 members.
The three variants record the same surface except for the accesses made by the one file LuaJIT rejects.

Events: 141 distinct event names are registered through `Events.<name>.Add` (110 in the client context, 53 in
the server context, some in both). The same 141 names are the ones touched.

Top globals by access count: ItemBodyLocation, ScriptManager, getSandboxOptions, MapObjects, getTextManager,
UIFont, Events, StashDescriptions, getText, getTexture.
Top members: add, instance, FindItem, getOptionByName, getValue, getFontHeight, setExclusive, OnNewWithSprite,
Small, Add.

Limit: this is what the files touch while loading. Almost all engine calls sit inside function bodies that run
later (event handlers, UI code), so the real surface is much larger. Closing that gap needs either a static
identifier pass over every call site, or a second phase that fires the registered handlers with stub arguments.
Also, feature tests of the form "define this global if it is nil" see a stub, so a few names in the global list
are not engine API at all; an exposed-class list is needed to tell them apart.

## Recommendation

Carry forward Lua 5.1 (vendored, via `mlua` feature `lua51`) as the baseline compat target, and keep the LuaJIT
build in the compat suite as the performance candidate. Reasons:

- The game's own VM is a Lua 5.1-like implementation; stock 5.1 accepts one shipped file that LuaJIT rejects, and its semantics (string and number handling, no `goto`, no extra libraries) are the closest
  starting point. Differences a mod author would see (extra globals, `__tostring` in `format`, iteration order)
  go the wrong way on LuaJIT.
- Load time is small on both (about 0.2 s for the whole shipped Lua), so load speed is not a reason to prefer
  LuaJIT. LuaJIT may still pay off in per-tick Lua cost later; that needs a handler-heavy benchmark, which this
  spike does not provide.
- Do not use the 5.2 compat mode: it changes comparison and length semantics for little gain.
- Revisit once the oracle probe of the game VM exists: if its iteration order or number formatting matches
  LuaJIT and not 5.1, the decision can flip.

## Open problems

1. Does the game's VM accept the two literal/escape forms that stock Lua rejects, and does it log errors for the
   missing modules? Check the stock server log from step 2.1.
2. Exact load order within a folder, and whether the game's `require` is case-insensitive.
3. Probe the game VM for iteration order, number formatting, `%s` formatting, integer versus float.
4. Surface completeness (see above): handler smoke phase or static scan; engine-global list from the exposed
   classes so unknown names can stay nil.
5. Stub results are not typed; numeric-returning functions need real return types before more files run clean.
6. Line endings are CRLF in most files (1,109 of 1,395); both VMs handle them.

## Update (step 2.5, harness author, 2026-11-03)

Open problems 1 to 3 are answered in [lua-vm-probe](lua-vm-probe.md): the game accepts the numeric-suffix literal and
the unknown escape (the file under `shared/Fluids` loads in the game); a missing `require` only logs a warning and
the calling file continues (the spike's `require` raised instead, so it stopped those files at the first missing
module); `require` is case-insensitive; the within-folder order compares the whole relative path case-insensitively
(`collect` in the spike now does this; counts for all three contexts and both VMs are unchanged); and the game's
VM matches neither candidate, with 5.1 the nearer one for what a mod author sees. The recommendation above stands.
