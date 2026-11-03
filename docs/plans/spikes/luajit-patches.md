# Spike 2.8: the game's VM semantics as a patch series on LuaJIT, with the JIT kept

Role: implementer, Track C (built from the probe battery's observations, the earlier spike notes and public
documentation; no decompiled source and no shipped-Lua behaviour code was read; the shipped Lua was only loaded as
data by the load check and the per-tick benchmark). Date: 2026-11-03. Roadmap step 2.8 in [roadmap](../roadmap.md).
Follows [lua-vm-approach](lua-vm-approach.md) (2.6, the stock Lua 5.1 patch series) and
[lua-pertick](lua-pertick.md) (2.7, which asked whether a LuaJIT variant is worth carrying).

"Patch" means a patch to the LuaJIT interpreter's own source (C, the DynASM assembly interpreter, the JIT recorder,
optimiser and x86 backend). The game's Lua scripts and mods are never modified. LuaJIT is MIT-licensed; the
patches carry its licence (a notices entry is needed if they leave the spike).

## Short answer

**A JIT-enabled patched LuaJIT is viable as the Lua VM.** It matches the game on more of the probe battery than
the patched Lua 5.1, passes the randomised table-order model check with the JIT on, keeps the JIT working, and on
the step 2.7 per-tick workloads runs at stock LuaJIT speed: with the JIT on it takes 0.38 to 0.92 of its own
interpreted time and 0.25 to 0.87 of the patched Lua 5.1's time.

1. Seven patches against the pinned LuaJIT (the tree bundled by the `luajit-src` crate 210.7.4+c6ffc14, LuaJIT 2.1
   rolling, release timestamp 1788856981) reproduce the game's VM behaviour that the stock-5.1 series reproduces,
   and more: **680 of 751 comparable probes agree with the game (lenient; 616 strict), against 665 (602) for the
   patched Lua 5.1 of step 2.6** and 472 to 474 for stock LuaJIT (its count varies by run because it randomises string
   hashes, and with them `pairs` order). The result is the same with the JIT on, with every loop compiled at once
   (`hotloop=1`) and with the JIT off.
2. **Table order is full insertion order**, including integer keys inserted out of order and hash keys inserted
   before array keys (25 of 25 order probes with the shim; patched 5.1: 20). A randomised model check of 20,000
   operation sequences (117,790 order comparisons, mixed key types, deletion, re-insertion, array growth and
   shrinking, traversal while deleting, `table.insert`/`remove`/`sort`/`#`/`unpack`/`next`, constructors) passes
   with **0 failures and the same digest with the JIT on, hot and off**.
3. The JIT keeps working on every patched path: hot `pairs` loops, appends, `%`, number-to-string compile into
   traces with **no aborts caused by the patches**, and allocation sinking of short-lived constructor tables still
   works. Per tick (12 workloads of step 2.7, 7 runs each): patched with the JIT on against stock LuaJIT with the
   JIT on 0.96 to 1.06; against the same patched build interpreted 0.38 to 0.92 (**the JIT is faster on every
   workload**); against the patched Lua 5.1 0.25 to 0.87. Costs that remain: floating-point `%` is exact (Java) and
   so about 8x slower than stock in compiled code (as fast as interpreted); appending to an existing array in
   compiled code is about 2x slower than stock (a helper call per new element).
4. The patches are 1,826 added and 273 removed lines in 29 files (681 of the added lines are a generated table);
   six of the seven apply to the pinned tree on their own (0002 needs 0001). The hard part, insertion order, is 616 added lines, most
   of them C in `lj_tab.c`; the assembly interpreter changes are 74 lines. (Step 6.1a, "Hardening" below, added 101 lines
   and fixed five defects found with a sanitizer build and a fuzzer; the numbers in the tables below are from step 2.8
   and still hold, see that section for what changed.)

## What was built

| Path | What |
|---|---|
| `spikes/luajit-patches/patches/0001..0007-*.patch` | The patch series (one behaviour each, unified diffs against the crate root, `patch -p1`). |
| `spikes/luajit-patches/build.sh` | Copies the pinned `luajit-src` crate from the cargo registry (fetches it if missing), applies the patches given (or `all`), builds the spike with `[patch.crates-io] luajit-src` pointing at the copy, passed with `--config` (no `Cargo.toml` edit). `nice -n 19`, `-j 2`. `LJP_SANITIZE=1` builds with AddressSanitizer and UBSan, `LJP_COVERAGE=1` with gcov (step 6.1a). |
| `spikes/luajit-patches/src/main.rs` | The runner `ljp`: `probe` (the 770-probe battery three ways), `eval` (one test file), `bench` (micro benchmarks), `load` (the shipped-Lua load check); `--jit on/off`, `--hotloop N`. |
| `spikes/luajit-patches/src/load.rs`, `prelude.lua.in` | The shipped-Lua load check, copied from spike 2.2 (our own code) with the probe and benchmark parts removed. |
| `spikes/luajit-patches/src/surface_shim.lua.in` | The library-surface shim for LuaJIT (the 2.6 shim plus LuaJIT's extras). |
| `spikes/luajit-patches/tests/order_model_check.lua.in` | Randomised table-order check against a reference model written in plain Lua (no `pairs` inside the model). |
| `spikes/luajit-patches/tests/constructor_order.lua.in` | Constructor insertion order (17 cases, each run 200 times). |
| `spikes/luajit-patches/tests/jit_sanity.lua.in` | Hot loops over every patched path: results, traces compiled, aborts with reasons, allocation sinking. |
| `spikes/luajit-patches/tests/patch_modulo.lua.in` | Java `%` values and a digest over integer, negative and float operands. |
| `spikes/luajit-patches/run_tests.sh` | The whole correctness suite for one build, in the three JIT modes. |
| `spikes/luajit-patches/run_san.sh`, `san_env.sh`, `san_wrap.sh`, `san-linker.sh`, `ubsan_sites.sh` | Step 6.1a: `run_tests.sh` under the sanitizer build, sanitizer options, stderr capture, the linker wrapper that puts the sanitizer runtimes first, UBSan sites reduced and compared with stock. |
| `spikes/luajit-patches/tests/fuzz_tables.lua.in`, `run_fuzz.sh`, `analysis/fuzz_summary.py` | Step 6.1a: the fuzzer (generated programs run with and without the JIT, model, constructors, number text, parser), the multi-worker driver, totals of a run. |
| `spikes/luajit-patches/tests/patch_hardening.lua.in`, `run_cov.sh`, `analysis/patch_coverage.py` | Step 6.1a: regression tests for the findings; coverage of the added lines (gcov). |
| `spikes/luajit-patches/bench.sh`, `analysis/bench_summary.py` | Micro benchmarks: interleaved rounds, one process per variant, pinned to one core. |
| `spikes/luajit-patches/analysis/probe_matrix.py` | Battery agreement per build and group, flips against a base, per-probe differences. |
| `spikes/luajit-patches/analysis/gen_numtext_tables.py` | Generates the power-of-5 tables of patch 0003 exactly (Python integers). |
| `spikes/luajit-patches/analysis/gen_numtext_cases.py` | Generates a number-text test with expected text from Python's shortest repr. |
| `spikes/luajit-patches/analysis/pertick_build.sh`, `pertick_compare.py` | The step 2.7 per-tick benchmark on the patched LuaJIT (copies that spike's source to `.local/ljp-pertick`, imports its driver unchanged, adds variants E and F). |

Outputs stay local under `.local/spikes/luajit-patches/` (probe JSON lines, load results, benchmark raw data).
`spikes/lua-load/` was read and its patch files and benchmark driver used, never changed.

## The pinned source and how the series is applied

- `mlua` 0.12.2 / `mlua-sys` 0.13.0 build LuaJIT from the `luajit-src` crate, version **210.7.4+c6ffc14** (in
  `spikes/luajit-patches/Cargo.lock`): LuaJIT 2.1 rolling at git `c6ffc14`, `luajit_relver.txt` 1788856981. `build.sh`
  pins that version (`PINNED`).
- This LuaJIT revision is newer than the one most documentation describes: it accepts `!=`, compound assignment
  (`+=`), `continue`, `const`, `goto`, bit operators (`& | ~ << >> ~>>`), `&&`/`||`, `?.`, `??`, short lambdas
  (`|x| ...`, `->`), `1_000`, `0b101`, `\u{...}` and `\z`. The game rejects all of them; patch 0005 turns them off.
- Build: `spikes/luajit-patches/build.sh <name> all` (or a list of patch files) writes
  `.local/spikes/luajit-patches/target-<name>/release/ljp`. The patched tree is a plain copy of the crate, so the same
  `--config 'patch.crates-io.luajit-src.path="..."'` works for any crate that uses `mlua` with `luajit` + `vendored`.
- Patches were made in a git work tree (`.local/spikes/luajit-patches/work`, one commit per patch) and exported with
  `git diff`; fixes found later were folded into the patch they belong to.

## The patches

| Patch | Files | Lines +/- | What | JIT | Difficulty / risk |
|---|---|---|---|---|---|
| `0001-ordered-tables` | `lj_tab.c/.h`, `lj_obj.h`, `vm_x64.dasc`, `lj_record.c`, `lj_meta.c/.h`, `lj_api.c`, `lj_parse.c`, `lj_opt_mem.c`, `lj_ircall.h`, `lj_gc.c`, `lj_state.c`, `lib_jit.c` (14) | 616 / 90 | Full insertion order for `pairs`/`next`/traversal (details below) | Traces compile; ITERN uses the patched `lj_vm_next`; stores into empty slots get a guard, a helper call or nothing (decided at record time); sinking kept | Hard; the core. Highest risk: a table bug is memory-unsafe. Covered by the model check in all JIT modes. |
| `0002-constructor-order` | `lj_parse.c`, `lj_tab.c` (2) | 213 / 65 | Constructor fields inserted in the game's order: named fields where they appear, positional items in batches of 50 | Parser only; the bytecode it emits is ordinary (TSETB, TSETM) | Medium (register handling for held items, the multiple-result tail). |
| `0003-number-text` | `lj_strfmt_num.c`, `lj_strfmt.h`, new `lj_numtext_tab.h` (3) | 857 / 1 (681 generated) | Java-style number text for `tostring`, `..`, `table.concat`, `%s`, shortest round-trip digits (Ryu algorithm) | IR TOSTR, buffer number puts and their constant folding call the same C function | Low; tested against Python on 2 million doubles. |
| `0004-java-modulo` | `vm_x64.dasc`, `lj_vmmath.c`, `lj_opt_narrow.c`, `lj_opt_fold.c`, `lj_asm.c`, `lj_asm_x86.h`, `lj_ircall.h`, `lj_vm.h` (8) | 66 / 36 | `%` keeps the dividend's sign, exactly (C `fmod`), everywhere | Integer `%` stays narrowed (helper with Java rule); FP `%` is a numeric IR MOD emitted as an inline x87 remainder loop | Medium (backend code); exact by construction. |
| `0005-lexer-rules` | `lj_lex.c`, `lj_parse.c` (2) | 31 / 77 | Lua 5.1 syntax as the game has it; `f`/`F`/`d`/`D` number suffix; unknown escapes keep the character | Not involved | Low. |
| `0006-library-surface` | `lj_arch.h`, `lib_ffi.c`, `lj_load.c`, `lj_strfmt.c` (4) | 22 / 2 | FFI compiled out; `loadstring` and friends load source text only; `%s` takes only strings and numbers | `%s` of non-strings was never compiled (stays NYI) | Low. |
| `0007-text-to-number` | `lj_strscan.c` (1) | 21 / 2 | Run-time text to number: hex text only with a binary exponent (`0x1p4`), never binary text | Same C function | Low. |

Plus the Lua shim at VM start (`surface_shim.lua.in`, 40 lines, spike code) and the game's own `stdlib.lua` (run as
data), as in step 2.6.

### 0001: insertion-ordered tables

Observed rule (probe battery, class B): `pairs` yields the live keys in the order they were first inserted;
overwriting keeps the place; assigning `nil` removes the key and assigning it again puts it last; this holds for every
key type, including integer keys inserted out of order (`3,1,2` iterates `3,1,2`; 300 keys inserted downward come
back downward) and hash keys inserted before array keys (`x,1,2,y`). The step 2.6 Lua 5.1 patch iterated the array
part first by index and missed those cases.

Design:

- **Hash part:** a doubly linked list of nodes in insertion order. The links live in a sidecar array of
  `{next, prev}` node indices placed right after the node array in the same allocation, so `Node` keeps its 24-byte
  layout and none of the JIT's hash-address arithmetic (`HREF`, `HREFK` slot offsets, `NEWREF`) or the template
  folding changes. The table gets `ohead`/`otail` and `amax` (16 bytes more per table). A deleted key stays linked
  (Lua keeps dead keys in their node), so traversal while deleting works as before.
- **Array part:** kept (so array access in traces stays a plain `AREF`), with an invariant: the live array keys are
  ascending and were all inserted before every live hash key. Then "array part in index order, then the hash list"
  is exactly insertion order. `amax` is an upper bound of the live array keys, lowered lazily (amortised O(1)).
  A store that would break the invariant (an array key below a live one, or after a live hash key) moves the array
  keys from that index upwards into the front of the hash order ("demotion"), then adds the key last. Resizing caps
  the array part so that only an ascending run at the start of the order lives there; keys leaving the array part go
  to the front of the hash order; hash keys are re-inserted in their order.
- **Refill:** a store into an existing slot that holds `nil` (a dead key) moves the key last when a live key follows
  it; otherwise its place is already equivalent to the end. This rule also makes constructor placeholder slots (the
  template's keys with non-constant values) keep their source position. The scan unlinks the dead keys it passes
  (a later refill appends them), so delete-and-re-add workloads stay O(1) amortised; placeholders are flagged at
  table duplication and stay put (the flag only affects this clean-up, never the order).
- **Traversal index:** the iteration index keeps LuaJIT's encoding: `0..asize-1` array slots, `asize` starts the hash
  part, `asize+1+i` continues after node `i` (follows its link). `lua_next`, `next()`, the ITERN bytecode,
  `lj_vm_next` (used by compiled `pairs`) and the recorder's type prediction all use it.
- **Interpreter (`vm_x64.dasc`):** ITERN and `lj_vm_next` follow the links (dead keys skipped); a store of a value into
  an empty array or hash slot (TSETV, TSETS, TSETB, GSET) leaves the fast path for the C path (`lj_meta_tsetv`, new:
  it receives the value, so storing `nil` into an empty slot changes nothing); TSETR checks for an empty slot; TSETM
  (constructor with a multiple-result tail) calls a C helper. Stores into live slots, all loads and new keys
  (already C) are unchanged.
- **Recorder (`lj_record.c`):** a store of a maybe-non-nil value whose old value was not proven non-nil gets a type
  guard on the old value (a slot that is empty at run time would be an insertion: the trace exits and the
  interpreter does it). A store into a slot that was empty at record time: for a table allocated in this trace and
  accessed only with constant keys, the order effect is decided at record time (each run of the trace does the same
  stores into a table in the same state), so nothing is emitted and **allocation sinking still works**; otherwise
  an array insertion emits a call `lj_tab_ainsert_ok` plus a guard (exit if a layout change is needed; the side trace
  then uses `NEWREF`), and a hash refill emits a call `lj_tab_hrefill` (it only moves links, which no IR reads).
  Dead-store elimination does not cross these calls (`lj_opt_mem.c`). A store without a call into an array slot of a
  new table is also allowed only while no key was added to that table in the trace (before 6.1a: always), because the
  bound of the live array keys (`amax`) is only kept up by `NEWREF` and the calls.
- **Structure check:** `jit.util.tabcheck(t)` (`lj_tab_verify`, 6.1a) returns nil when the links, the tail, the array
  bound, the live keys in the list and the lookups of the live keys agree, else a text; hidden from scripts with `jit`.
- **C API:** `lua_rawset`, `lua_rawseti`, `lua_settable`, `lua_setfield` treat nil-into-empty as no change.

### 0002: constructor order

Observed: `{ 10, 20, 30, x = 1, y = 2, [100] = 5, [-1] = 6, [2.5] = 7 }` iterates `x,y,100,-1,2.5,1,2,3`. That is
the order Lua 5.1's own compiler produces (named fields are stored as they are parsed; positional items are held in
registers and stored in batches of 50 with SETLIST, flushed before the field after a full batch and at the end;
Lua 5.1 reference source, `lparser.c`, public). The patched parser keeps positional items in registers (constants
need none), stores them at the flush points, puts constants into the template only while no field has been stored
at run time, and keeps a multiple-result tail (`{..., f()}`) adjacent to its TSETM by emitting the held stores after
the whole tail expression and rotating them below it (they borrow the registers the call is about to fill; step 6.1a
changed this from moving only the call chain, which wrote registers out of order and limited the chain to 63
instructions). A positional `nil` is stored at run time when a named field was seen (it removes an explicit key of
that index, as the list store of Lua 5.1 does); a live template constant stays when a non-constant store of the same
key follows; a constant never fills the placeholder of a nil field. Mixed tables get no array-part hint (their
positional keys follow hash keys, so they would be demoted anyway).

### 0003: number text

Rule (probe battery): integral values below 1e14 print as integers; otherwise the shortest digits that read back to
the same double, decimal for 1e-3 <= |x| < 1e7 (`0.30000000000000004`, `9.9E-4` below), otherwise `d.dddE<exp>`
with at least one fraction digit (`1.0E14`, `9.007199254740992E15`); `inf`, `-inf`, `nan`; `-0` prints `0`.
LuaJIT routes every internal number-to-text conversion through the format code `STRFMT_G14`; the patch redefines it
as a marker value the format-string parser can never produce, so user formats (`string.format("%.14g")`, `%g`, `%f`)
keep C behaviour. The digits come from an implementation of the Ryu algorithm (U. Adams, PLDI 2018; written for this
patch) with exact power-of-5 tables generated by `gen_numtext_tables.py`. Checked against Python's shortest repr on
2,000,000 doubles (random bit patterns, decimals, powers of 2 and 10 and their neighbours, denormals, boundaries):
**0 mismatches**, interpreter and JIT (`tostring` and concatenation). Known difference: the game prints the smallest
denormal as `4.9E-324` (an old JDK quirk), the shortest form is `5.0E-324`.

### 0004: Java `%`

`a % b` has the sign of `a` and equals C `fmod` exactly (`-7 % 3` is `-1`, `7 % -3` is `1`, `5 % 0` is `nan`).
Everywhere: the interpreter's `vm_mod` uses the x87 partial remainder (exact, repeated until complete); constant
folding in the parser and the JIT uses `fmod`; integer `%` in traces keeps LuaJIT's narrowing with a Java-rule
`lj_vm_modi` (the `i % 2^k` to `AND` fold is off, it is wrong for negative `i` under this rule); FP `%` in traces is
a numeric `IR_MOD` that the x86 backend emits inline as the same x87 loop. The digest test over integer, negative
and float operands is identical with the JIT on, hot and off.

### 0005: lexer and parser rules

Measured game rules (battery): `goto`, labels, `continue`, `const`, `!=`, `+=`, `&`, `~`, `//`, `1_000`, `0b1`,
`0xA.8p1`, `1L`, `1ULL` and non-ASCII identifiers are compile errors; `goto` is an ordinary name; `1.5f`, `1f`,
`1.5F`, `1d` are numbers (suffix ignored); an unknown escape keeps the character (`'\q'` is `q`, `'\x41'` is `x41`).
The patch makes `const`, `continue`, `goto` plain names, rejects the extension symbols in the lexer, turns compound
assignment off, removes `\x`, `\u{}` and `\z`, drops a decimal `f`/`d` suffix and rejects binary and hex-fraction
literals and the FFI integer suffixes. 25 probes; the shipped file with a suffix literal and the one with an unknown
escape now load (0 syntax errors in 1,395 files).

### 0006: library surface

- FFI is compiled out (`LUAJIT_DISABLE_FFI` forced in `lj_arch.h`; a stub `luaopen_ffi` keeps `mlua` linking).
- `loadstring`/`load` without an explicit mode accept source text only: LuaJIT does not verify bytecode, and a
  crafted chunk is a way to native code. The engine can still pass a mode explicitly.
- `string.format("%s", x)` accepts only strings and numbers (the game raises for `nil`, booleans and tables, also
  with `__tostring`).
- The Lua shim at VM start hides `bit`, `jit`, `newproxy`, `gcinfo`, `table.move`, `coroutine.isyieldable` in addition
  to the 2.6 list, and replaces the package library's `require` (it can load native modules through `cpath` even with
  `package` hidden). The engine keeps the `jit` table for itself in the registry before the shim runs (the runner
  checks that scripts see no `jit` while the host still calls `jit.status()`). With FFI absent, `debug`, `package`,
  `require` and `string.dump` gone and bytecode loading refused, scripts have no route to native code that this
  spike knows of.

### 0007: text to number at run time

Observed: `tonumber('0x10')` and `'0x10'+0` fail in the game, `tonumber('0X1p4')` is 16 (Java's number syntax needs
the binary exponent for hex), `tonumber('0b1')` is nil. Applies to `tonumber` and to string arithmetic; literals in
source are the lexer's business (0005). (6.1a fixed a read past the end of the string when the text had leading blanks
or a sign.)

## Test results

### Probe battery (751 comparable probes, lenient; strict in the last row)

Cumulative builds (`pN` = patches 0001 to 000N), plain VM and with the game's `stdlib.lua` and the surface shim;
`ll:` columns are the step 2.6 outputs for comparison:

| group | probes | stock | p1 | p2 | p3 | p4 | p5 | p6 | all (p7) | all + `stdlib.lua` | all + `stdlib.lua` + shim | stock + `stdlib.lua` + shim | ll: patched 5.1 + shims (2.6) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| number to string | 121 | 70 | 70 | 70 | 110 | 112 | 112 | 112 | 112 | 112 | 112 | 70 | 113 |
| string to number, coercion | 48 | 42 | 42 | 42 | 44 | 44 | 44 | 44 | 48 | 48 | 48 | 42 | 45 |
| format and tostring | 91 | 69 | 69 | 69 | 72 | 72 | 72 | 79 | 79 | 79 | 79 | 69 | 75 |
| table iteration order | 25 | 5 | 22 | 23 | 23 | 23 | 23 | 23 | 23 | 23 | 25 | 8 | 20 |
| table length, insert, remove, select, unpack | 41 | 29 | 29 | 27 | 27 | 27 | 27 | 27 | 27 | 27 | 30 | 32 | 30 |
| table.sort | 13 | 6 | 6 | 6 | 6 | 6 | 6 | 6 | 6 | 12 | 12 | 12 | 12 |
| string library and patterns | 63 | 50 | 51 | 51 | 51 | 51 | 51 | 51 | 51 | 55 | 55 | 54 | 55 |
| math | 34 | 14 | 14 | 14 | 16 | 16 | 16 | 16 | 16 | 18 | 28 | 25 | 28 |
| globals and libraries | 150 | 76 | 76 | 76 | 76 | 76 | 76 | 77 | 77 | 77 | 144 | 142 | 141 |
| syntax | 81 | 57 | 57 | 57 | 58 | 58 | 81 | 81 | 81 | 81 | 81 | 57 | 80 |
| metatables | 30 | 24 | 24 | 24 | 24 | 24 | 24 | 24 | 24 | 24 | 26 | 26 | 25 |
| errors, coroutines, closures, load | 52 | 29 | 29 | 29 | 29 | 29 | 31 | 31 | 31 | 32 | 39 | 37 | 40 |
| other | 2 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| **all, lenient** | 751 | 472 | 490 | 489 | 537 | 539 | 564 | 572 | 576 | 589 | **680** | 575 | 665 |
| all, strict | 751 | 437 | 455 | 454 | 502 | 504 | 529 | 530 | 533 | 546 | **616** | 519 | 602 |

Probes gained per patch (cumulative, plain VM): 0001 +16 to +18 (stock varies by run), 0002 -1 (two `#`-with-holes
probes that stock LuaJIT matched by accident of its template sizing stop matching, one order probe starts), 0003
+48, 0004 +2, 0005 +25, 0006 +8, 0007 +4; the game's `stdlib.lua` +13 and the surface shim +91 on top. The full build
gives the same results with the JIT on, with `hotloop=1` and with the JIT off (680 / 680 / 680 lenient, 616 strict,
identical in every group).

Against stock LuaJIT, only two probes stop matching: `# after removing middle` and `unpack count with holes` (the
game's `#` rule is a separate behaviour, not attempted; both answers are valid Lua borders). Against the patched Lua
5.1 with its shims, 17 probes start matching (order, `%s`, hex-text numbers, syntax, library surface) and 3 stop:
`for` with a zero step, `yield` across `pcall` (two known LuaJIT differences from spike 2.5) and `math.log` with a
base (now handled in the shim; the count above includes it).

The 71 remaining differences (lenient) of the full build with the shim: the game's error values and coroutine
behaviour, including its defects (13), `string.format` and `tostring` edge cases (`%d` of huge values, `%x` of
negatives, `%.2f` rounding, `%.20f`, `%q`, `__tostring` returning a non-string, `table.concat` of booleans) (12), `#`
with holes, `select`/`unpack`/`table.insert`/`table.remove` edge cases and `#` of a two-byte UTF-8 string (11),
number-text edges (the smallest denormal, `1/-0`, address formats of `tostring` on tables, functions and coroutines,
`for` with string limits or a zero step) (9), string library edges and Unicode strings (8), last digits of `sin`,
`cos`, `tan`, `exp`, `log`, `atan` (Java `StrictMath`) (6), library members not in the stand-in list, `_VERSION`,
`os.time` time zone (6), `nan`/`nil` as table keys, `-0` as a key, `getmetatable` of a number (4), `table.sort` with
a hole (1), `string.rep` with a number argument (1). None is in the scope of this step; the list is printed by
`analysis/probe_matrix.py . all_surface --diff all_surface`.

### Table-order model check

`tests/order_model_check.lua.in`: 20,000 random rounds (key mix of small integers 0..39, sparse and negative integers,
`2^31`, floats, booleans, table keys, strings; insert, overwrite, delete, delete and re-add, ascending and descending
integer runs, string-key growth, `table.insert`/`remove` at the end and at a position, `table.sort`, `unpack`, `#`,
traversal while deleting the current or other keys and overwriting, forced collections; some rounds start from
constructors with array part, constants or placeholders), then fixed hot loop shapes (ascending and descending fills,
hash then array, stack push/pop, objects in a loop, constructor order, sparse integers). Each comparison checks
`pairs` and, for a quarter, `next`.

| Mode | Rounds | Comparisons | Failures | Digest |
|---|---|---|---|---|
| JIT off | 20,000 | 117,790 | 0 | 734316933 |
| JIT on, `hotloop=1` (every loop compiled at once) | 20,000 | 117,790 | 0 | 734316933 |
| JIT on, default thresholds | 20,000 | 117,790 | 0 | 734316933 |
| Second seed (777), JIT off / `hotloop=1` / default | 100,000 each | 586,486 each | 0 | 1716122062 in all three |

The check found three real bugs during development, each now covered: a nil store into an empty slot moved a dead
node (broke traversal while deleting); a trace recorded when a slot was empty called the insertion helper when the
slot was live at run time (wrong order; helpers now check the slot); the demotion path on a live slot created a
duplicate key (also the cause of a 40x slowdown in the first JIT run).

Constructor order (`tests/constructor_order.lua.in`, 17 cases including multiple-result tails, `f(g())` tails,
batches of 50, nil items, nested constructors, run 200 times each): 0 failures with the JIT on, hot and off.

### JIT sanity (`tests/jit_sanity.lua.in`)

| Case | Stock: traces / aborts | Patched: traces / aborts |
|---|---|---|
| `pairs` over 1,000 string keys x300 | 3 / 0 | 3 / 0 |
| `pairs` over an array of 10,000 x30 | 3 / 0 | 3 / 0 |
| `pairs` over a mixed table x300 | 3 / 1 | 4 / 0 |
| `next()` loop x300 | 3 / 1 | 3 / 0 |
| building string-key tables | 2 / 0 | 2 / 0 |
| `t[#t+1]` append 200,000 | 3 / 0 | 3 / 0 |
| descending integer keys | 4 / 0 | 5 / 0 |
| delete and re-add | 1 / 0 | 1 / 0 |
| objects `{x=,y=,z=}`, objects `{name=v, 1, 2}` | 1 / 0, 1 / 0 | 1 / 0, 1 / 0 |
| `%` on integers and negatives, on floats | 1 / 0, 1 / 0 | 1 / 0, 1 / 0 |
| `tostring` of numbers, concatenation of numbers, `string.format` | 1, 1, 2 / 0 | 1, 1, 2 / 0 |

The stock aborts are LuaJIT's ordinary "leaving loop in root trace" / "inner loop in root trace". Results are
identical with the JIT on, hot and off. Allocation sinking: 200,000 iterations creating `{x=i, y=i}` or `{i, i+1}`
allocate **0 KB** with the JIT (28 MB and 20 MB interpreted), as in stock LuaJIT.

### Shipped-Lua load check (1,395 files, context "all")

| Build | OK | Syntax errors | Run-time errors (stub artifacts, as in 2.2) |
|---|---|---|---|
| stock LuaJIT | 1,369 | 2 | 24 |
| patched LuaJIT (`all`) | 1,371 | 0 | 24 |

The two syntax errors of stock LuaJIT (a `1.5f`-style literal, an unknown escape) are gone; nothing got worse. The
per-tick benchmark's loader (2.7 code) reports 1,373 files OK on the patched VM.

### Memory

`collectgarbage("count")`, JIT off: 100,000 tables of four string fields 16.3 MB stock, 20.8 MB patched (+28%); one
table of 100,000 string keys 7.0 MB, 8.0 MB (+14%); an array of 1,000,000 numbers 7.9 MB both. (Patched 5.1 in 2.6:
+33% and +20%.) The cost is the link pair per hash node (8 bytes) and 16 bytes per table.

## Performance

Measured after step 2.7 finished (no `lua-load-spike` benchmark running, no game process; load average 6.2 to 7.0
from other agents' IO, the benchmark core 99% idle), each process pinned to one idle core.

### Per-tick workloads (step 2.7's benchmark, the realistic case)

The step 2.7 fake engine and workloads, unchanged (its driver imported by `analysis/pertick_compare.py`), 7 interleaved
repeats of 2,000 ticks after 500 warm-up ticks, medians of the per-run medians in microseconds per tick (min to max).
B patched Lua 5.1.5; C stock LuaJIT, JIT on; D stock LuaJIT, JIT off; E patched LuaJIT (all seven patches), JIT on;
F the same, JIT off. B, C, D are 2.7's binaries; all five load the shipped Lua with the game's `stdlib.lua` and 2.7's
shim.

| workload | B patched 5.1 | C LuaJIT stock JIT | D LuaJIT stock JIT off | E patched JIT | F patched JIT off | E/F | E/C | E/B | F/D |
|---|---|---|---|---|---|---|---|---|---|
| `events_tick` | 2.73 (2.67-2.80) | 2.00 (1.95-2.04) | 2.21 (2.14-2.33) | 1.97 (1.91-2.01) | 2.20 (2.14-2.26) | 0.90 | 0.99 | 0.72 | 1.00 |
| `events_periodic` | 4.08 (4.07-4.16) | 2.44 (2.42-2.54) | 3.01 (2.98-3.04) | 2.47 (2.39-2.52) | 3.03 (2.94-3.07) | 0.82 | 1.01 | 0.61 | 1.01 |
| `events_mods` | 672 (654-715) | 413 (399-433) | 546 (527-656) | 422 (413-478) | 557 (540-572) | 0.76 | 1.02 | 0.63 | 1.02 |
| `timed_update` | 1.15 (1.12-1.18) | 0.78 (0.75-0.80) | 0.92 (0.88-0.98) | 0.78 (0.74-0.83) | 0.91 (0.89-0.93) | 0.86 | 1.00 | 0.68 | 0.99 |
| `timed_lifecycle` | 6.02 (5.91-6.15) | 5.10 (4.94-5.17) | 5.25 (5.20-5.55) | 5.25 (4.99-5.43) | 5.72 (5.45-5.96) | 0.92 | 1.03 | 0.87 | 1.09 |
| `ui_hud` | 19.7 (18.8-20.4) | 10.7 (10.5-11.6) | 15.0 (14.6-16.7) | 11.1 (10.8-12.0) | 15.2 (14.8-16.6) | 0.73 | 1.03 | 0.56 | 1.01 |
| `ui_context` | 23.3 (22.0-23.5) | 12.8 (11.9-13.1) | 17.7 (17.0-18.6) | 12.5 (12.2-13.0) | 17.8 (17.2-18.4) | 0.70 | 0.97 | 0.53 | 1.00 |
| `ui_inventory` | 242 (241-246) | 99.1 (96.7-104) | 165 (160-168) | 104 (101-106) | 165 (161-167) | 0.63 | 1.05 | 0.43 | 1.00 |
| `ui_crafting_list` | 295 (292-315) | 215 (210-221) | 262 (258-267) | 211 (199-229) | 260 (254-263) | 0.81 | 0.98 | 0.72 | 0.99 |
| `ui_combined` | 590 (582-603) | 267 (254-278) | 411 (406-420) | 278 (273-282) | 430 (418-435) | 0.65 | 1.04 | 0.47 | 1.05 |
| `micro_pure` | 55.0 (53.6-55.6) | 13.2 (12.2-13.6) | 26.6 (26.2-27.0) | 14.0 (13.8-14.5) | 37.1 (36.7-37.7) | 0.38 | 1.06 | 0.25 | 1.40 |
| `micro_bridge` | 123 (120-178) | 102 (97.3-157) | 121 (119-122) | 97.9 (96.1-132) | 115 (113-165) | 0.85 | 0.96 | 0.80 | 0.95 |

- **JIT on against the same patched build interpreted (E/F): 0.38 to 0.92, faster on all 12 workloads.** The
  requirement of the step holds where it matters.
- **Cost of the patches with the JIT (E/C): 0.96 to 1.06**, inside the run-to-run spread. Interpreted (F/D) 0.95 to
  1.09, except `micro_pure` 1.40 (it builds many small tables; a store into an empty slot leaves the assembly fast
  path for C in the interpreter).
- **Against the patched Lua 5.1 (E/B): 0.25 to 0.87**, the same gains step 2.7 measured for stock LuaJIT (C/B).
- JIT traces on these workloads (`--jit-trace`, one run each): 2,471 traces started, 261 aborts, with the same abort
  classes as stock LuaJIT (3,177 / 326): "leaving loop in root trace", loop unroll limit, NYI `UCLO`/`FNEW`, inner
  loops, down-recursion; one "NYI: mixed sparse/dense table" (a LuaJIT limit on non-integer number keys). No abort
  comes from the order, `%`, number-text or lexer patches. Raw: `.local/spikes/luajit-patches/pertick_jittrace.txt`.

### Micro benchmarks (`bench.sh`, our own snippets)

3 interleaved rounds, each case repeated 9 times in-process (median taken), milliseconds, median of the three rounds;
load average 6.5 to 6.8. "Order only" is patch 0001 alone; "Lua 5.1 patched" is the step 2.6 series built from
`spikes/lua-load/patches/` (with its first, slow number formatter).

| case | LuaJIT stock, JIT | LuaJIT patched, JIT | LuaJIT patched, JIT off | LuaJIT stock, JIT off | order only, JIT | Lua 5.1 patched | patched JIT / patched JIT off | patched JIT / stock JIT |
|---|---|---|---|---|---|---|---|---|
| `pairs` over 100k string keys x10 | 7.2 | 8.0 | 9.2 | 7.9 | 7.7 | 60.4 | 0.87 | 1.11 |
| `pairs` over a 1,000-entry table x2000 | 4.4 | 4.4 | 5.1 | 4.5 | 4.4 | 39.2 | 0.86 | 1.01 |
| `pairs` over an array of 1e6 x5 | 11.9 | 14.5 | 18.7 | 14.0 | 13.9 | 65.7 | 0.78 | 1.22 |
| string-key fill 200k + lookups x5 | 43.5 | 48.5 | 59.5 | 55.9 | 53.5 | 376 | 0.81 | 1.11 |
| 300k small objects `{x=,y=,z=}` | 22.5 | 24.7 | 34.2 | 23.6 | 22.4 | 44.2 | 0.72 | 1.10 |
| array fill + sum 1e6 x3 | 4.2 | 11.3 | 31.9 | 17.3 | 8.8 | 37.9 | 0.35 | 2.72 |
| `t[#t+1]` append 1e6 | 1.9 | 4.4 | 37.0 | 32.6 | 3.5 | 38.1 | 0.12 | 2.26 |
| `table.insert` 1e6 | 2.0 | 4.2 | 39.3 | 37.1 | 3.5 | 42.9 | 0.11 | 2.12 |
| delete + re-insert 20k string keys x20 | 8.1 | 9.0 | 13.2 | 12.7 | 9.2 | 61.1 | 0.68 | 1.11 |
| `%` 1e7, integers and negatives | 43.2 | 43.0 | 122 | 54.1 | 42.9 | 131 | 0.35 | 0.99 |
| `%` 1e7, floats | 7.5 | 60.1 | 61.4 | 37.0 | 7.5 | 89.2 | 0.98 | 7.99 |
| `tostring` of 300k fractions | 28.5 | 25.9 | 17.9 | 30.2 | 18.6 | 288 | 1.44 (*) | 0.91 |
| `tostring` of 300k integers | 17.8 | 17.7 | 18.7 | 21.3 | 13.7 | 51.7 | 0.94 | 0.99 |
| concatenation with numbers 300k | 27.2 | 26.6 | 29.1 | 30.2 | 29.6 | 689 | 0.91 | 0.98 |
| method calls 3e6 | 1.1 | 1.1 | 26.4 | 26.5 | 1.1 | 50.8 | 0.04 | 1.00 |

(*) An artefact of the collector state left by the earlier cases in the same VM: the same loop run alone in a fresh
VM (best of 9) takes 26.0 ms with the patched JIT, 28.7 ms patched interpreted, 27.3 ms with the stock JIT.

Reading it:

- The patched build with the JIT is faster than interpreted in every case except FP `%`, where both run the same
  exact x87 remainder (about 6 ns per operation; the interpreter needs nothing more, the trace nothing less).
- Costs of the order patch in compiled code: appending to an array that already exists costs one helper call per
  new element (`lj_tab_ainsert_ok`, about 2 ns): 2.1x to 2.7x stock on pure append loops, still 8x faster than
  interpreted. `pairs` and string-key building cost 1.0x to 1.2x. Delete-and-re-insert is at 1.1x after the clean-up
  rule (the first version was 119x, an O(n^2) scan; found by this benchmark).
- Number text with the shortest-digits formatter is as fast as stock LuaJIT's `%.14g` (0.91 to 0.99), and 11x to 26x
  faster than the first 5.1 formatter of step 2.6.
- FP `%` is 8x stock in compiled code, the price of the exact Java result (stock LuaJIT's `a - floor(a/b)*b` is
  neither exact nor Java's sign). Integer `%` is unchanged. The shipped Lua has 61 `%` sites, most on integers.

## What other architectures need

The C parts (table code, recorder, parser, lexer, number text, library) are architecture-neutral. Per architecture
(ARM64 first, then x86 32-bit, ARM, PPC, MIPS):

- the assembly interpreter: ITERN and `lj_vm_next` following the links (about 40 lines), the empty-slot store
  paths of TSETV/TSETS/TSETB/GSET and TSETR (about 20), TSETM calling `lj_tab_setm` (10), the value pointer for
  `lj_meta_tsetv` (2), and `vm_mod` with the Java rule (ARM64 has no x87: an exact `fmod`, either a call to C `fmod`
  or a short exact loop; about 20 lines);
- the JIT backend: a numeric `IR_MOD` (on non-x86 targets call an exact `fmod` helper instead of the inline x87 loop;
  the recorder's `lj_opt_narrow_mod` needs that switch) and, on ARM/ARM64/PPC, their assembly `lj_vm_modi` with the
  Java sign rule;
- nothing else: the IR, alias analysis, sinking and snapshot changes are shared.

An estimate of 150 to 250 lines per architecture, ARM64 tested on hardware we do not have here.

## Hardening (step 6.1a)

Role: implementer, Track C (spike code and notes only; no decompiled source, no shipped-Lua behaviour read; the shipped
Lua is loaded as data by the load check, as in step 2.8). Date: 2026-11-03. Two agents did this step: the first was cut
off by the usage limit with the build, the suites, three fuzz campaigns and the fixes done but nothing written; the
second (this text) verified what was on disk, wrote it up, triaged the one remaining fuzz finding and reran the campaign.
What the second agent could not recover is marked "not recorded".

### The sanitizer build

    LJP_SANITIZE=1 spikes/luajit-patches/build.sh final-asan all       # series 0001-0007 on the pinned tree
    LJP_SANITIZE=1 spikes/luajit-patches/build.sh stock-asan           # same flags, no patches (for comparison)

Choices (all in `build.sh`, `san_env.sh`, `san-linker.sh`):

- **Compiler flags** (`TARGET_CFLAGS`, so the code generators `buildvm` and `minilua` stay plain):
  `-fsanitize=address,undefined -fno-omit-frame-pointer -g -O1` (`-O1` keeps the runs fast enough for the fuzzer and the
  reports exact).
- **System allocator** (`-DLUAJIT_USE_SYSMALLOC`): LuaJIT's own allocator hands out slices of big mmap blocks, which
  AddressSanitizer cannot see into. With the system `malloc` every table, string, array part and node vector is a
  heap block of its own with red zones, so an out-of-bounds read of a string or a node vector is reported at the first
  byte. (mlua, which the spike links, already passes its own allocator callback that ends in the system `malloc`; the
  define covers the allocator LuaJIT creates itself.) Cost: no coverage of the LuaJIT allocator, which the series does
  not touch.
- **Assertions** (`-DLUA_USE_ASSERT -DLUA_USE_APICHECK`): the VM's internal asserts and the C API argument checks are
  on, including the recorder's and the assembler's. The patched `lj_tab.c` asserts nothing of its own; its structure is
  checked by `jit.util.tabcheck` (below).
- **Linking**: rustc puts the sanitizer runtimes after libc in the link line, so `malloc` would not be intercepted;
  `san-linker.sh` puts `-lasan -lubsan` first (`-fuse-ld=bfd -Wl,--no-as-needed`).
- **Run options** (`san_env.sh`): `detect_leaks=0` (the process exits without closing the state),
  `detect_stack_use_after_return=1`, `check_initialization_order=1`, `strict_string_checks=1`, `abort_on_error=0`;
  UBSan `halt_on_error=0` and `print_stacktrace=0`. UBSan must not halt: the stock VM has undefined-behaviour sites of
  its own (below). Stack traces are off because the sanitizer's unwinder crashes when it walks through the assembly
  frames of a trace exit. `san_wrap.sh` keeps a copy of stderr per process so reports survive the test scripts' filters.
- **Not covered**: the assembly interpreter (DynASM output) and the machine code of compiled traces are not
  instrumented. For those the checks are indirect: `jit.util.tabcheck` after every fuzz operation, the differential run
  (interpreter against compiled code) and the model comparison.

`jit.util.tabcheck(t)` (patch 0001, `lj_tab_verify`, 40 lines, hidden from scripts like the rest of `jit.util`) checks the
links, the tail, the array bound `amax`, that every live key is in the order list and found by lookup, and that no
live hash key lies in the array range. The fuzzer calls it on every table it dumps.

### Correctness suite under the sanitizer (`run_san.sh final-asan 20000`)

`run_tests.sh` through the sanitizer binary, each of the first four lines in all three modes (JIT on, `--hotloop 1`,
`--jit off`):

| Check | Result with the series (all three modes) | Stock, same flags |
|---|---|---|
| Table-order model check (20,000 rounds, 117,790 comparisons) | 0 failures, digest 734316933 in all modes | fails (stock order differs) |
| Constructor order | 0 failures | fails |
| Number text against shortest round trip (199,955 cases) | 0 mismatches | 150,537 mismatches |
| `%` (patch 0004) and the regression tests of this step (`patch_hardening.lua.in`) | 0 failures | not applicable |
| JIT sanity (results with JIT on, hot, off) | identical | differ |
| Probe battery (751 comparable) | 680 lenient, 616 strict, same in all three modes (as step 2.8) | 576 / 533 |
| Shipped-Lua load check | context all: 1,395 files, ok 1,371, syntax_fail 0, runtime_fail 24 (same as the unsanitized build) | 1,369 ok, 2 syntax_fail |
| AddressSanitizer errors / `LuaJIT ASSERT` failures | 0 / 0 | 0 / 0 |

UBSan reported 56 unique sites for the series and 58 for stock (`ubsan_sites.sh final-asan stock-asan`, count of
unique `file:line:column` plus message). None is in code the series wrote except one: the sites are the assembler's
unaligned stores into the machine code buffer (`lj_asm_x86.h` 29, `lj_emit_x86.h` 14, `lj_asm.c` 2), the parser's
tagged small integers stored in a `GCobj` pointer (`lj_parse.c` 6), two left shifts of signed values (`lj_buf.c`,
`lj_bcread.c`), a shift in `lib_jit.c`, an unaligned load there, and a null `GCobj` member access in `lib_base.c`.
Compared by file and message, stock has the same sites; the one extra kind is an unaligned 2-byte store in
`lj_asm_x86.h` from the x87 emitter that patch 0004 (Java `%`) uses; it is the same pattern as the other 14 emitter
sites, x86 allows it, and it is not a bug in the series. No site is in `lj_tab.c`, `lj_record.c`, `lj_strfmt_num.c`,
`lj_meta.c` or `lj_lex.c`. (Stock's own sites are stock-LuaJIT findings: harmless on x86-64 with this compiler, not
reported upstream.)

### The fuzzer (`tests/fuzz_tables.lua.in`, `run_fuzz.sh`, `analysis/fuzz_summary.py`)

Five kinds of cases, chosen round robin, one seed per case printed before the case runs (a crash names its case; a
failing case is reproduced with `FUZZ_PART=<kind> FUZZ_CASE_SEED=<seed>`):

- **prog** (39% of the cases): a generated Lua program of 3 to 12 blocks, each block a loop (hot loop, function called in a loop,
  straight line) over four shared tables A to D (named, array, mixed, empty) with operations drawn from: stores and
  loads with integer, float, string, boolean, table, negative, huge (`2^53+i`, `i*1e300`), `-0`, `1/(i%5)` (inf) and
  `'1'`/`1` keys and values nil, false, tables; `rawset`/`rawget`; assignment of nil to absent keys; `table.insert` (with
  and without position), `remove`, `sort` (default and comparison), `concat`, `unpack`; nil and NaN keys through
  `rawset` and `setkv` (error text compared); `next` with absent keys (error text compared); `__index`/`__newindex`
  chains (to other tables, to `rawset`, to functions, `__index` function) into empty slots; array demotion shapes
  (keys added out of order, filled backwards, holes, hash keys before array keys); traversals while deleting, while
  `rawset`-ting, with `next`, in a coroutine; constructors of 21 shapes in hot loops (sunk allocations, stored
  afterwards); weak tables; `collectgarbage` ('collect', 'step') in the middle of loops. Each program runs twice, once
  with its functions barred from the JIT (`jit.off(f, true)`) and once normally, and the logs must be identical.
  The program also calls `tabcheck` on all four tables after every block, and checks that a stored value reads back.
  Programs containing operations whose result Lua leaves open (adding keys during a traversal, weak tables) are marked
  and only checked for crashes; differences in them are counted (`ub_diffs`), not failures.
- **model** (23%): random operations on plain tables and on tables with `__newindex`/`__index` chains, compared after
  every operation with a reference model of the insertion-order rule (order, values, `#` of sequences, traversal while
  deleting), `tabcheck` after every operation.
- **ctor** (15%): random constructors (named, bracket, positional, calls and varargs as the tail, nil items, more than
  50 positional items, long argument lists), content and key order against the rule measured on the game.
- **conv** (8%): number text round trips, run-time text to number, the same value through `tostring`, `..`,
  `string.format('%s')`, `table.concat`.
- **parse** (15%): token soup and mutations of generated programs given to the compiler (nothing is run).

`run_fuzz.sh` runs W workers (`nice -n 19`), each in slices of 60 s with a new seed per slice, cycling through JIT on,
`--hotloop 1` (twice as often: most compiler paths), JIT off; every fourth slice runs the collector all the time
(`setpause 1`, `setstepmul 400`). All under the sanitizer build. 8 workers on a 32-core machine (load from other agents
about 14 to 16); 24 cores stayed free.

**Coverage of the lines the series adds** (`run_cov.sh`, gcov build `final-cov`, `analysis/patch_coverage.py` counts
executable lines added by the patches): 657 executable added lines; the existing tests alone reach 649 (98.8%); with
the fuzzer (120 s per mode and one stress run) 652 (99.2%). The five lines no run reaches (`LJP_COV_LIST=1 analysis/patch_coverage.py`): the two message lines of `tabcheck` (they run
only when a table is inconsistent), `lj_meta_tset` (a one-line wrapper nothing calls), the `.0` branch of the fixed
notation writer for digits that fit before the point (`lj_strfmt_num.c:481`), and the `amax` reset in `lj_tab_clear`
(`table.clear`, which the game's scripts do not have). `lj_record.c` went from 45 of 48 to 48 of 48 with the fuzzer (the recorder paths for stores through
`__newindex` chains and `rawset` in traces).

### Findings and fixes

Five defects in the series, all fixed in the patches (they still apply cleanly to the pinned tree: checked with
`patch -p1` on a fresh copy of `luajit-src-210.7.4+c6ffc14`, and the result is identical to the tree of the `final-asan`
build). None corrupted memory; one read memory it should not have. Each has a regression test that failed before the
fix (`tests/patch_hardening.lua.in`, new cases in `tests/constructor_order.lua.in`). The first fuzz campaigns' failure
files were deleted when each defect was fixed, so seeds are not recorded for them; the descriptions come from the
fixes, the tests and the previous agent's notes.

| # | Patch, file | Defect | Effect | Found by | Fix |
|---|---|---|---|---|---|
| 1 | 0007 `lj_strscan.c` | The check for the binary exponent in hex text (`memchr` for `p`) took the length of the whole string while starting after leading blanks and a sign. | Out-of-bounds read of up to (blanks + sign) bytes past the end of the string, for `tonumber('   0x10')` and `'  0x10' + 0`. A read only; the result was not used wrongly. | AddressSanitizer (system malloc build): read past the end of a string object | Count only the bytes after the prefix. Test: leading blanks and sign cases in `patch_hardening.lua.in` |
| 2 | 0001 `lj_record.c` | A trace stored into the array part of a table allocated in the same trace without a helper call, but did not keep the bound of the live array keys (`amax`) valid when keys were added earlier in the trace. | A key deleted and added again went before a live key inserted earlier: wrong `pairs` order in compiled code only; `tabcheck` reported `live array slot above amax`. No memory access outside the table. | Fuzzer and `tabcheck` with compiled code (`--hotloop 1`) | `rec_order_static` refuses the call-free store when the table has had a `NEWREF` in the trace (array stores only). Tests: five shapes in `patch_hardening.lua.in` |
| 3 | 0002 `lj_parse.c` | A constructor whose last item is a call or vararg moved only the call chain below the held stores: registers were written out of order (the recorder assumes every register below the highest one written is written first), and a chain longer than 63 instructions was refused with "too many syntax levels". | Registers written in an order the recorder does not expect (a risk for compiled code) for `{ v, x = 1, f(...) }` shapes, and a compile error for long argument lists. The first agent's notes do not say which of the two the fuzzer saw first. | Fuzzer (constructors with a call tail) | The whole expression of the tail is rotated below the held stores (`bcins_rotate`), the stores borrow the registers the call fills. Tests: tail after 300 held items, tail with 93 arguments, vararg tail after a stored key, tail with held registers |
| 4 | 0002 `lj_parse.c` | A positional `nil` after a named or bracket field was dropped at compile time. Lua 5.1 stores it with the list store, which removes an explicit key of that index. | `{ [1] = v, nil }` kept key 1. Content, not memory. | Fuzzer `ctor` model | A positional nil is stored at run time once a field was seen. Tests: "positional nil removes explicit key", "nil item after a field" |
| 5 | 0002 `lj_parse.c` | Constants of a repeated key or after a nil field were put into the template without regard for the placeholder of an earlier nil field, or overwrote a live constant with a placeholder. | Wrong insertion order for `{ g = nil, c = 2, g = 3 }`, `{ h = nil, [1] = 5, h = 8 }`, `{ h = 3, a = 4, h = v + 5 }`. Order only. | Fuzzer `ctor` model | A constant does not fill a placeholder; a live constant is kept in place. Tests: "repeated key keeps first place", "constant for a nil field goes last", "nil field, bracket key, constant" |

Also added in this step: `jit.util.tabcheck` (used by the tests and the fuzzer only). The step added 101 lines to the series in all (see the first section).

Fuzzer false positive (the only failing case of the first full campaign, `FUZZ_PART=prog FUZZ_CASE_SEED=1064191516`,
garbage-collector stress, JIT on): the program called `next(t, 0.5)` after `t[0.5] = nil` on a key the table did not have.
An assignment of nil to an absent key leaves a dead key in the node vector until the next rehash, and when the
collector clears dead keys is not defined, so the call errors in one run and succeeds in the other. Reproduced with the
JIT off, with and without collector stress (8 and 6 successes of 200 calls), so it is not a JIT difference. Stock
LuaJIT leaves dead keys the same way. Fix in the generator: the probe uses keys no other operation stores (`-7.25`,
`123456.5`). Not a defect of the series.

### Campaigns

| Run | Build | Slices | Cases | Operations compared | Result |
|---|---|---|---|---|---|
| smoke, trial2, campaign1, campaign2 (first agent; before the last fixes, files of fixed failures deleted) | `all-asan`, `all2-asan` | 12, 30, 88, 56 | 23,671 / 56,806 / 189,542 / 101,435 | 0.9M / 2.2M / 7.4M / 4.0M | the findings above |
| `final`: 8 workers, 2,220 s wall (14:19 to 14:57); the one failing case is the false positive below, seeds 866,010,001 and up | `final-asan` (the series as in the patches) | 296 | 531,644 (205,034 prog, 122,702 model, 81,584 ctor, 40,788 conv, 81,536 parse) | 20.9M model operations | 0 crashes, 0 AddressSanitizer errors, 0 assertion failures, 1 failing case (the false positive above); 365 flagged programs differ as expected |
| `stockub` (control): the same fuzzer on stock LuaJIT | `stock-asan` | 6 | not applicable | not applicable | 25,424 failing cases (stock order differs from the model: expected), 0 crashes. Shows the fuzzer detects differences |
| `final2`: 8 workers, 2,400 s wall (14:57 to 15:37), after the generator fix, `nice -n 19` | `final-asan` | 320 | 517,164 (199,493 prog, 119,369 model, 79,354 ctor, 39,670 conv, 79,278 parse) | 20.4M model operations | 0 crashes, 0 failing cases, 0 AddressSanitizer errors, 0 assertion failures (all 320 slices exit 0 with a summary); 377 flagged programs differ as expected. Seeds 723,010,001 to 723,080,040. JIT on 237,036 cases, `--hotloop 1` 152,472, JIT off 127,656, collector always running 34,530 |

By mode in `final`: JIT on 240,819 cases, `--hotloop 1` 155,323, JIT off 135,502; with the collector running
all the time 34,933 cases. UBSan sites seen by the fuzzer: the same files as in the suite (assembler, emitter, parser,
`lj_buf.c`, `lj_bcread.c`, `lib_jit.c`, `lib_base.c`), none in `lj_tab.c` or `lj_record.c`.

### Stock LuaJIT findings (not in the series)

- 58 UBSan sites in the pinned tree (listed above by file): unaligned stores into the code buffer, shifts of signed values
  in `lj_buf.c`/`lj_bcread.c`/`lib_jit.c`, tagged integers in `GCobj` pointers in `lj_parse.c`, a null `GCobj` member access in
  `lib_base.c`. No memory error follows from any of them on x86-64 with this compiler; the stock suite and fuzzer
  produced no AddressSanitizer error.
- `t[k] = nil` on an absent key keeps a dead key that makes `next(t, k)` succeed until a rehash or a collector cycle (above);
  the same in stock and in the series (it is not a defect, but a program must not rely on `next` with a key it never stored).
- Stock `string -> number` for hex text is fine; the out-of-bounds read of defect 1 is in the series (0007).

### What was not done

- The assembly interpreter and compiled trace code are not instrumented (no sanitizer for machine code that the JIT
  generates); they are covered by differential and structure checks only.
- Windows and other architectures were not built or fuzzed.
- Seeds of the failures found in the first campaigns are not recorded.

## Upgrade and rebase cost

LuaJIT 2.1 is a rolling release; `luajit-src` follows it. The series touches files that change upstream from time to
time (`lj_record.c`, `lj_parse.c`, `vm_x64.dasc`, `lj_tab.c`), and this revision already added syntax extensions
since the versions most documentation describes (they forced patch 0005). Expect a rebase to need hand work on
0001 and 0005 each time upstream touches tables, the recorder or the lexer; the rest is local. Procedure: copy the
new crate into the git work tree, `git am`/`patch` the series, fix rejects, rebuild, and rerun `run_tests.sh`
(3 minutes) and `bench.sh`; the probe battery, the model check and the per-tick benchmark are the acceptance test.
Pin a revision and upgrade deliberately, not with every crate update.

## Risks and limits

- **Memory safety.** The table patch is C inside the VM; a bug can corrupt memory. Step 6.1a built the series with
  AddressSanitizer and UBSan, ran the tests under it and ran a fuzzer for 37 minutes and again for 40 minutes on 8 cores (see "Hardening"):
  five defects found and fixed (one out-of-bounds read, none a corruption), 0 findings on the final series. The assembly
  interpreter and compiled traces are not covered by the sanitizer.
- **Coverage of the JIT paths.** The model check runs its random operations through traces (hot loops compiled at
  once), but trace shapes are those our tests create. The fuzzer of step 6.1a adds generated programs (stores through
  `__newindex` chains into empty slots, `rawset` in traces, traversals while deleting, coroutines, constructors in
  loops) compared between compiled code and the interpreter; mods with unusual patterns may still reach recorder paths
  not exercised there.
- **Demotion.** Tables that receive array keys out of order or after hash keys lose their array part (correct, but
  integer access becomes hash access). Common shapes (arrays filled in order, objects with fields) are unaffected;
  objects that also carry a list in their integer keys are slower than in stock LuaJIT.
- **FP `%` cost** (see performance) and the per-element helper call when traces append to existing arrays.
- **Not done:** the game's `#` rule, Unicode strings, `%d`/`%x`/`%q` edge cases, `tostring` of tables and functions,
  the old-JDK form of the smallest denormal, `require` rules (host side), other architectures.
- Only x86-64 Linux was built and run. Windows x64 shares the assembly but was not built.

## Verdict

**Viable, and the step's acceptance condition is met: the JIT stays on and compiled code is faster than the same
patched build interpreted, on all 12 per-tick workloads (0.38 to 0.92 of the time) and on every micro case except
FP `%` (equal).** In detail:

- Behaviour: probe agreement 680 of 751 (patched Lua 5.1: 665); table order complete (25 of 25 order probes, model
  check 0 failures in all JIT modes); number text, `%`, lexer rules, library surface and run-time number parsing
  match the battery; scripts cannot reach native code (no FFI, no bytecode loading, no native `require`).
- Speed: per tick the patched LuaJIT is as fast as stock LuaJIT (0.96 to 1.06 with the JIT) and 1.15x to 4x faster
  than the patched Lua 5.1. Step 2.7 measured that difference as 2% to 6% of a frame today and 5% to 15% if the rest
  of the frame gets three times faster.
- Cost: 1,826 added lines in 29 files (1,145 hand-written, 681 generated), of which about 130 are assembly
  interpreter and JIT backend code; an
  invasive patch to the table core of a C VM, re-applied on each LuaJIT upgrade; x86-64 only so far (150 to 250
  lines per further architecture); two known slow spots (FP `%`, appends in traces) and two known memory costs (+14%
  to +28% on hash-heavy tables).

What it changes: step 2.7's recommendation ("no LuaJIT variant now") rested on LuaJIT not matching the game's table
order and `%`; that blocker is gone. Its second condition (Lua's share of a Rust-engine frame above about 15%) is still
unmeasured. The choice between keeping patched Lua 5.1 as the only VM and adopting (or adding) the patched LuaJIT is
the owner's; the evidence here is that the LuaJIT option now costs nothing in parity and keeps its speed.

## Reproduce

    spikes/luajit-patches/build.sh stock                  # pinned LuaJIT, no patches
    spikes/luajit-patches/build.sh all all                # the full series
    spikes/luajit-patches/build.sh p1 0001-ordered-tables.patch     # any subset, in order
    spikes/luajit-patches/run_tests.sh all 20000          # battery x3 modes, model check, constructors, JIT sanity, load
    LJP_SANITIZE=1 spikes/luajit-patches/build.sh final-asan all   # step 6.1a: sanitizer build
    spikes/luajit-patches/run_san.sh final-asan 20000     # the suite above under it, with the UBSan sites
    spikes/luajit-patches/run_fuzz.sh final-asan 8 2220 final 60   # 8 workers, 37 minutes, slices of 60 s
    python3 -I spikes/luajit-patches/analysis/fuzz_summary.py .local/spikes/luajit-patches/fuzz/final
    python3 -I spikes/luajit-patches/analysis/probe_matrix.py . stock all all_surface ll:all_surface --flips
    spikes/luajit-patches/bench.sh 3 9 25                 # micro benchmarks (needs target-puc, below)
    # patched Lua 5.1 for comparison: copy lua-src 551.0.2, apply spikes/lua-load/patches/0001..0004, then
    #   cargo build --release --no-default-features --features lua51 --config 'patch.crates-io.lua-src.path="<copy>"'
    #   with CARGO_TARGET_DIR=.local/spikes/luajit-patches/target-puc
    spikes/luajit-patches/analysis/pertick_build.sh
    python3 -I spikes/luajit-patches/analysis/pertick_compare.py run --out .local/spikes/luajit-patches/pertick.jsonl \
        --reps 7 --variants B,C,D,E,F --workloads events_tick,ui_inventory,...
    python3 -I spikes/luajit-patches/analysis/pertick_compare.py summary .local/spikes/luajit-patches/pertick.jsonl
