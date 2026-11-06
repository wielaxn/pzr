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

## Step 6.1d: further patches 0008 to 0017

Role: implementer, Track C (inputs: the probe battery and its recorded game outputs, our own spike notes, public
documentation; the game's own JRE only to run small Java snippets of ours for calibration of the number-format rule, see
"Number formatting"; no decompiled source and no shipped-Lua behaviour code; the shipped Lua and the Workshop mods were only
counted, as plain statistics). Date: 2026-11-04. Roadmap step 6.1d in [roadmap](../roadmap.md). Ten more patches, one
behaviour each, written in `.local/spikes/luajit-patches/work` (one commit per patch), exported to
`spikes/luajit-patches/patches/` and copied to `crates/lua/luajit-patches/` (the two directories are identical apart from the
README); `build.sh all` applies the whole series (0001 to 0017) to the pinned tree without rejects.

### Result

| | before (0001 to 0007) | after (0001 to 0017) |
|---|---|---|
| probe agreement, lenient | 680 of 751 | **732 of 751** (727 from the patches, 5 from the spike shim, below) |
| probe agreement, strict | 616 | **665** |
| JIT on / `hotloop=1` / JIT off | 680 / 680 / 680 | 732 / 732 / 732 (identical in every group) |
| model check (20,000 rounds, 117,790 comparisons) | 0 failures, digest 734316933 | 0 failures, digest 734316933 in all three modes |
| shipped-Lua load check (1,395 files) | ok 1,371, syntax errors 0 | ok 1,371, syntax errors 0 |

Per group (lenient / strict; `all_surface` of step 2.8 against this step's final build with the spike shim):

| group | probes | before lenient | before strict | after lenient | after strict |
|---|---|---|---|---|---|
| number to string | 121 | 112 | 110 | 121 | 118 |
| string to number, coercion | 48 | 48 | 41 | 48 | 41 |
| format and tostring | 91 | 79 | 65 | 91 | 77 |
| table iteration order | 25 | 25 | 23 | 25 | 23 |
| table length, insert, remove, select, unpack | 41 | 30 | 30 | 40 | 40 |
| table.sort | 13 | 12 | 11 | 13 | 12 |
| string library and patterns | 63 | 55 | 49 | 60 | 53 |
| math | 34 | 28 | 19 | 28 | 19 |
| globals and libraries | 150 | 144 | 140 | 149 | 145 |
| syntax | 81 | 81 | 80 | 81 | 80 |
| metatables | 30 | 26 | 22 | 29 | 25 |
| errors, coroutines, closures, load | 52 | 39 | 25 | 45 | 31 |
| other | 2 | 1 | 1 | 2 | 1 |
| **all** | 751 | 680 | 616 | 732 | 665 |

The 67 probes that count in lenient but not in strict are all pairs of errors whose texts differ (the game's texts name Java
exception classes and use their own wording); they are one class, "VM error message texts" (below).

### The 71 remaining differences, ranked by how often the construct appears

Counts are plain occurrences in the installed Lua (`media/lua`, 1,395 files) and in the Workshop mods on this machine
(8,663 files; regular expressions over the text, so a few percent of noise from comments and strings). They only set the
order of work.

| group of differences (probes) | construct | game | mods | what was done |
|---|---|---|---|---|
| `#` with holes, `select`, `unpack`, `table.insert`/`remove` edges (11) | `#name` | 1,316 | 6,952 | 0008, 0009 |
| | `table.insert` / `table.remove` | 2,061 / 60 | 20,356 / 306 | 0009 |
| | `select(` / `unpack(` | 34 / 23 | 54 / 69 | 0008, 0009 |
| `string.format` edges (12) | `string.format` calls | 222 | 1,153 | 0010, 0011 |
| | `%f` forms (`%.2f`, `%5.1f`) | 138 | 770 | 0010 |
| | `%d`/`%i` / `%x`,`%X`,`%o` / `%q` / `%g` | 206 / 18 / 0 / 1 | 790 / 265 / 7 / 10 | 0010 (`%g` not matched) |
| tostring and `table.concat` edges (6) | `tostring(` / `table.concat` | 1,252 / 6 | 12,217 / 303 | 0011 |
| number-text and loop edges (9) | `for` with an explicit step (not countable for step 0) | 1,644 | 4,471 | 0012 |
| string library edges and Unicode (8) | `gsub` / `find` / `sub` / `byte,char,upper,lower` | 140 / 152 / 118 / 120 | 496 / 881 / 420 / 406 | 0013; Unicode not done |
| | `string.rep` / `:len` | 7 / 55 | 16 / 26 | 0013 |
| last digits of `sin cos tan exp log atan` (6) | `math.sin/cos/tan` / `exp,log` / `atan,asin,acos` | 8 / 2 / 4 | 241 / 13 / 38 | not matched |
| errors, coroutines (13) | `error(` / `pcall` / `coroutine.` | 18 / 0 / 0 | 154 / 1,745 / 4 | 0014 (the VM part) |
| library members, `_VERSION`, `os.time` (6) | `os.time` / `getmetatable(` | 0 / 4 | 96 / 9 | 0016 (`_VERSION`, `collectgarbage`); the rest in the shim |
| `nan`/`nil`/`-0` keys, `getmetatable` of a number (4) | `rawset`/`rawget` | 2 | 52 | 0015; the number metatable in the shim |
| `table.sort` with a hole, `string.rep` with a text count (2) | `table.sort` | 117 | 298 | 0008 (`#`), 0013 |

Reading it: the table-length, format, `tostring` and `table.insert` rules touch constructs used thousands of times, which is
why they came first. The math functions are used 8 to 241 times and only their last digit differs.

### The patches

Numbers are measured on the cumulative build (probes lenient; each line adds to the previous one).

| Patch | Files | Lines +/- | Probes | What | JIT |
|---|---|---|---|---|---|
| `0008-table-length` | `lj_tab.c` | 20 / 21 | +6 (686) | `#t` is a binary search over the whole index range of the array part (`lo=0, hi=asize-1`, upper half when the middle element is present), then on into the hash part only if every probe up to the top found an element. `{1,2,nil,4}` is 2, `{nil,nil,3}` is 0, `{1,2,3}` after `t[2]=nil` is 1, a 10-element table after `t[5]=nil, t[10]=nil` is 9 (array part of 16). `unpack` and `table.sort` use the same length | The length hint of `IR_ALEN` is ignored (`lj_tab_len_hint` calls `lj_tab_len`): a hint could name another border of a table with holes. Cost below |
| `0009-table-library-rules` | `lib_table.c`, `lib_base.c`, `lj_ffrecord.c`, `host/buildvm_libbc.h` | 19 / 17 | +5 (691) | `table.remove(t, pos)` with `pos` past the end removes the last element and returns `t[pos]`; `table.insert` with more than three arguments inserts the third at the second; `select(n, ...)` with `n` below 1 returns nothing (no error) | `select` recording returns no values for a negative constant. The Lua-coded `table.remove` is bytecode that LuaJIT keeps pre-built in `host/buildvm_libbc.h`: the patch carries the regenerated header (two changed rows). To regenerate after a change: build the pinned tree unpatched (the patched build has no FFI, which `host/genlibbc.lua` needs) and run it with the changed `lib_*.c` |
| `0010-number-format` | `lj_strfmt.c`, `lj_strfmt_num.c`, `lj_strfmt.h` | 109 / 25 | +10 (701) | `%d` converts to a Java long (NaN is 0, saturating) and prints the plain digits of that value as a double (`2^62` is `4611686018427388000`); `%x`, `%o`, `%u` of a negative value show the low 32 bits (`-1` is `ffffffff`); `%f` multiplies by ten once per decimal, rounds half to even and prints plain shortest digits (`%.2f` of `0.005` is `0.00`, `%.20f` of `0.1` is `0.10000000000000000000`); `%q` escapes only `"` and a newline | All paths end in `lj_strfmt_putfnum_int/_uint/putfnum`, so interpreter, trace code and constant folding use the same C code |
| `0011-object-text` | `lj_strfmt.c`, `lj_strfmt_num.c`, `lj_buf.c`, `lib_base.c`, `lj_tab.c`, `lj_ffrecord.c`, headers | 105 / 26 | +7 (708) | Default text of a table (`table 0x...`, plus `{  }` when empty), function (`function 0x...`, a Lua function `closure 0x...`) and coroutine (`se.krka.kahlua.vm.Coroutine@...`); a `__tostring` that returns a number gives Java's text (`5` becomes `5.0`), another object its default text; `table.concat` writes `null` for an element that is not a string or number | `tostring` of an object with `__tostring` is no longer recorded (the interpreter calls the metamethod and converts the result), a trace through it aborts; `table.concat` in traces never takes the error exit |
| `0012-number-edges` | `lj_strfmt_num.c`, `lj_lex.c`, `lj_meta.c`, `lj_opt_narrow.c`, `lj_record.c`, `vm_x64.dasc` | 29 / 8 | +6 (714) | The smallest denormal prints `4.9E-324`; `-x` is computed as `0 - x` at run time (`1/-z` for `z = 0` is `+inf`); a `for` loop with a text value raises an error; a step of 0 counts as negative; a hex literal of 2^63 or more is a syntax error | Unary minus is an `IR_SUB` from zero; a zero step is never traced; `FORI` stores `-0` for a zero step |
| `0013-string-library-rules` | `lib_string.c`, `lj_ffrecord.c` | 25 / 21 | +4 (718) | `find` with a negative start begins at the first character; back references (`%1`) raise `invalid capture index`; `gsub` with a table and no value for the key uses the key text, with a function returning `false` writes `null`; `string.rep` with a text count raises an error | The recorder leaves the negative-start `find` and the text-count `rep` to the interpreter |
| `0014-error-and-coroutine-rules` | `lib_base.c` | 8 / 6 | +4 (722) | `error(v)` raises `v` unchanged (no `file:line:` prefix, any level), `error()` raises nothing; `coroutine.resume` of a dead coroutine raises the text `Can not resume coroutine that is in status: dead ...`; `coroutine.status` of the running coroutine raises (a Java null-pointer text, a defect of the game that scripts can see) | Not involved |
| `0015-nil-nan-keys` | `lj_tab.c`, `lj_tab.h`, `lj_meta.c` | 12 / 4 | +2 (724) | `t[nil] = v`, `t[nan] = v` and `rawset` with those keys are accepted and forgotten (the store goes to a scratch slot) | The recorder already refuses stores with nil or NaN keys |
| `0016-library-values` | `lib_base.c` | 3 / 1 | +2 (726) | `collectgarbage()` returns nothing; `_VERSION` is the game's text | Not involved |
| `0017-syntax-error-text` | `lj_err.c`, `lj_errmsg.h` | 5 / 2 | +1 (727) | A syntax error names the chunk as given (`=c:1:`) and quotes the token with backquotes | Not involved |

Added lines in all: 335, removed 131, in 18 files; the whole series 0001 to 0017 is 2,164 added and 404 removed lines in 37 files (681 added lines are the generated table of 0003). The same series is in `crates/lua/luajit-patches/`; `cargo test -p pz-lua`
(with and without default features) passes with it.

Spike shim additions (`src/surface_shim.lua.in`, spike code; the crate's `library_shim.lua` is outside this step and must get
the same, see "For the shim"): a number metatable (`getmetatable(1)` is a table, indexing a number gives nil instead of an
error; +2 probes), and presence stand-ins for the members the game's Java side adds: `string.__index`, `string.sort`,
`coroutine.__index`, `math.isBetweenInclusive`, `length2`, `length2sq`, `rangesOverlap` (+3 probes). With the old spike
shim the patches reach 727, with the new one 732.

### Number formatting: what the recorded outputs say, and what they do not

- `%f`, `%d` follow one rule, verified on every `%f`, `%d`, `%.0f`, `%.20f`, `%.3f` probe: multiply by ten per decimal,
  round to an integral double with ties to even, print that double as the shortest digits followed by zeros, put the point in.
  The tie behaviour (`%.2f` of `0.005` gives `0.00`, `%.0f` of 0.5, 1.5, 2.5 gives 0, 2, 2) rules out C's exact-binary
  rounding and Java's `Formatter` (which rounds half up). The multiplication method (repeated `* 10`, one `*` by `10^p`, or a
  division by `10^-p`) is not determined by the data; all three agree on every `%f` probe. The patch repeats `* 10`.
- `%.17g` of `sin`, `cos`, `tan`, `exp`, `log`, `atan` (6 probes) does not fit any one of these methods: `sin(1)` and `cos(1)`
  show shortest digits padded with a zero (`0.84147098480789650`, `0.54030230586813980`); `tan(1)` and `exp(1)` fit a
  division by `10^-16` of the correct double; `atan(1)` needs the double two units above the correct one, or repeated
  `* 10`; `log(10)` shows no trailing zero where `sin(1)` keeps one. **The values themselves look right**: with the correct
  doubles and a digit method that is not fixed by these 6 samples every digit string can be explained except `exp(1)`,
  where the game's digits (`...452`) come from the double `e` and not from fdlibm's `StrictMath.exp(1)` (`...455`).
  The task's assumption that the game uses `StrictMath` is therefore not supported by the recorded output for `exp`,
  and no fdlibm port was written. Not matched; needs a wider probe (below).
- `%g` and `%e` were left as C does them (all 17 other `%g`/`%e` probes agree).

### Remaining differences (19 probes), classified

(1) matchable and done is everything above. The last 19:

| Class | Probes | What and why |
|---|---|---|
| (2) matchable but large: Unicode strings | 4: `string.char(256)`, `string.upper` of a non-ASCII text, `#` of `"\195\169"`, `string.byte` of the same | Design note below. It closes 4 probes, fewer than the 8 that justify implementing it in this step. |
| (2) matchable, needs more oracle data: last digits | 6: `sin cos tan exp log atan` at `%.17g` | The digit rule for `%g` with a precision of 15 or more (above). A probe sweep with `%.15g`, `%.16g`, `%.17g` and `%.17f` over 40 values, and the same doubles printed through `math.floor(x * 2^k)` to see their bits, would fix both the formatter and which functions differ. |
| (2) matchable, host layer: error values of `pcall` | 3: `pcall(error, {code=7})`, `pcall(error, 42)`, `pcall(5)` | The game's `pcall` returns four values (false, the error value, a traceback text, an exception object) and the texts are `<text> <exception class>`. The exception object is a bridge value, so this belongs in the `pz-lua` host layer that wraps `pcall` (spec E9 of the bridge), not in the VM and not in the shim. Left as the next step for the bridge owner. |
| (2) matchable, needs a measurement: call depth | 1: `deep recursion 5000` | The game stops between 190 and 5,000 nested calls with a Java stack-overflow text. LuaJIT stops at 65,500 stack slots. The limit has to be found with a bisecting probe (300, 1,000, 2,000, 3,000) and then set through `LJ_STACK_MAX`/a frame counter. |
| (2) matchable but invasive: `-0` as a key | 1: `t[0] = "z"; return t[-0]` | In the game `-0` and `0` are different keys (Java `Double.equals`). Needs a change of key equality in `lj_tab_get`, the hash for numbers, the interpreter's table fast paths and the recorder's `HREF`/`HREFK`. About 60 lines, risk in the order patch; one probe. |
| (3) nondeterministic in the game | 1: `os.time{...}` | The game's value equals the table read as UTC; ours is read in the machine's zone (UTC-5 here). Whether the game forces UTC or follows the zone of the machine that ran the oracle is not visible in one sample, and a patch to `timegm` would be wrong if it follows the zone. |
| (4) game defect or Java runtime behaviour needing a VM subsystem | 3: `coroutine.wrap` error propagates, `yield across pcall`, `yield across metamethod` | The first and the third abort the host script run in the game (`host-abort: ...`): there is no result to match. In `yield across pcall` the game turns a yield inside a protected call into an error that `pcall` catches; LuaJIT's `pcall` and `yield` share the frame mechanism of the interpreter and the trace exits, so changing that is a rewrite of that subsystem (`vm_x64.dasc` `pcall`/`coroutine_yield`, `lj_err.c` unwinding, the recorder's `recff_pcall`). |
| shim: library members | 3: string, math and coroutine extras | Done in the spike shim (counted in 732); the crate's `library_shim.lua` needs the same members. |

Blockers in the owner's sense (classes 3 and 4): 4 probes (`os.time`, and the three coroutine ones). Everything else is
matchable. If the Unicode patch is added the count rises by 4; the digit rule and the host-layer `pcall` close 9 more.

### Unicode strings: design note (not implemented)

Measured need: 4 probes in the battery. In the shipped Lua, 3 of 1,395 files contain non-ASCII bytes (all in comments, none in
a string); in the Workshop mods 326 of 8,663 files do (333 lines with a non-ASCII byte inside a quoted string, mostly
translation tables). The game's own text comes from translation files read on the Java side, so non-ASCII strings reach Lua
through `getText` and similar calls; the string library then works on Java characters (UTF-16 units), not bytes: `#` and
`sub` count characters, `byte` returns the character code, `char(256)` makes one character, `upper` changes accented letters.

What it would take in LuaJIT: keep strings as UTF-8 bytes in memory (so hashing, interning, `..`, `==`, table keys and the JIT's
string operations stay as they are) and change only what counts or indexes characters:

- `string.len`/`#s`, `sub`, `byte`, `char`, `upper`, `lower`, `reverse`, `find`/`match`/`gmatch`/`gsub` positions and `.`/class
  matching, `format("%c")`, `%s` width and precision: convert character index to byte offset and back. About 250 lines in
  `lib_string.c` and `lj_str.c`, plus a flag on the string object ("pure ASCII", set when the string is created, one pass
  over the bytes that is cheap next to the hashing) so that the ASCII case keeps today's cost. A string of invalid UTF-8 would
  count bytes.
- The inlined `#s` of the interpreter (`BC_LEN`) and `IR_FLOAD STR_LEN` in traces read the byte length: they must guard on the
  flag (exit to the C path when it is not ASCII) or read a stored character length. `recff_string_sub`, `_byte`, `_char`,
  `_find`, `_rep`, `_format` and the buffer operations assume bytes; each needs the same guard. About 150 lines of assembly and
  recorder code, the risky part.
- `upper`/`lower` need a table of case pairs (a few hundred ranges from the public Unicode data, as Java's `Character` uses).
- Estimate 500 to 700 lines, medium to high risk (the recorder paths), closes 4 of the 751 probes and the unknown number of
  mod behaviours that cut or measure non-ASCII text. The sanitizer build and fuzzer would need generators for multi-byte text.

### For the shim (`crates/lua-api/src/boot/library_shim.lua`; not edited here)

The spike shim shows the measured members: a number metatable with `__index` that finds nothing (`getmetatable(1)` is a table,
`n.x` is nil), `string.__index`, `string.sort`, `coroutine.__index`, `math.isBetweenInclusive`, `math.length2`,
`math.length2sq`, `math.rangesOverlap`. The stand-ins are ours and carry no game text. A number metatable disables the
interpreter's inline `tostring` of numbers (it falls back to a C call; traces are unaffected).

### Costs of the new rules

Measured in-process with the JIT on, best of 9, milliseconds (load average about 12 from other agents; the earlier binary and
the new one in turn):

| case | before | after |
|---|---|---|
| `t[#t+1] = i`, 8 elements, 250,000 tables | 40.9 | 40.6 |
| same, 100 elements, 20,000 tables | 17.0 | 19.7 |
| same, 1,000 elements, 2,000 tables | 9.7 | 15.8 |
| same, 100,000 elements, 20 tables | 8.4 | 68.0 |
| `table.insert(t, i)`, same four sizes | 42.6 / 17.5 / 9.8 / 8.5 | 40.5 / 20.3 / 15.4 / 68.0 |
| `table.remove(t)` 1e6 | 32.7 | 36.5 |
| `-x` 3e6 | 0.6 | 1.1 |

The length is a binary search now and the compiled code no longer trusts a length hint, so appends to very large arrays
cost what the interpreter's do (about 35 ns). Arrays of tens or hundreds of elements, the usual size in the scripts, cost
0% to 16% more. Step 6.1c (a length cache in the table) is the place to win this back; the game's rule depends on the array
capacity, so a cache would have to be kept in step with `lj_tab_resize`. `string.format`, `tostring` of numbers and
`%.2f` were not slower in the micro cases (below 0.1 ms per 500,000 calls in both builds, not resolved by this
measurement).

### Tests and checks of this step

- `tests/patch_rules.lua.in` (new): 97 direct checks for patches 0008 to 0016, each run 300 times, and 6 differential cases
  (the same source loaded twice, one copy barred from the JIT with `jit.off(f, true)`, 400 seeds each: `#` with holes with
  `unpack` and `concat`, `insert`/`remove` on lists, `select` with small and negative indexes, `%d %x %f %q` of random
  values, unary minus and loops with a step, object text); 0 failures with the JIT on, `hotloop=1` and off.
  `run_tests.sh` picks it up (`tests/patch_*.lua.in`). One defect was found by the author's own review and fixed in 0013
  before the final runs: `find(s, p, 0)` (start 0) had lost the clamp to the first position and returned nil; the checks
  `find with init 0`, `match with init 0`, `find past the end` and the crate test cover it.
- `analysis/gen_numtext_cases.py` expects `4.9E-324` for the smallest denormal now (199,955 cases, 0 mismatches).
- `tests/fuzz_tables.lua.in`: nil and NaN keys are expected to be accepted (patch 0015), and the program generator logs `ok`
  for them (the stored value of `rawset` is the table itself, whose address differs between runs). Seven new operations in the
  generated programs (compiled against interpreted): `#` and `select('#', unpack(t))` of tables with holes, `table.remove`
  with positions 0, -1, 1, 5, 100, nil and `#t+1`, `table.insert` with extra arguments, `string.format` of `%d %x %.2f %.0f
  %5.1f` over integers, fractions, huge and negative values, `tostring` of tables, functions and `-(i%3-1)` (addresses masked),
  `select` with 0, negative and small indexes, `table.concat` with holes.
- `crates/lua/tests/vm.rs`: `the_game_rules_of_the_later_patches_hold_with_the_jit_on_off_and_hot`.

### Sanitizer, fuzzer and crate checks of the final series

- **Sanitizer build** (`LJP_SANITIZE=1 build.sh s12-asan all`, then `run_san.sh s12-asan 20000`): the whole suite passes in the
  three JIT modes (model check 0 failures, digest 734316933; constructor order 0; number text 199,955 cases 0 mismatches;
  `patch_hardening` 0; `patch_modulo` identical digest; `patch_rules` 0; JIT sanity identical with the JIT on, hot and off; load
  check ok 1,371 / syntax errors 0). AddressSanitizer errors 0, `LuaJIT ASSERT` failures 0. UBSan: 56 unique sites, the same 56
  as before the step, in the same files (assembler and emitter, `lj_parse.c`, `lib_jit.c`, `lj_buf.c`, `lj_bcread.c`,
  `lib_base.c:137`); none in `lj_tab.c`, `lj_strfmt.c`, `lj_strfmt_num.c`, `lj_record.c`, `lib_string.c`, `lj_lex.c`.
- **Fuzzer** (`run_fuzz.sh s12-asan 4 600 s12 60`, 4 workers, 10 minutes, sanitizer build, new generator operations above): 40
  slices, 80,456 cases (31,014 generated programs, 18,572 model, 12,352 constructor, 6,176 conversion, 12,342 parser), 3.16 million
  model operations, 0 crashes, 0 failing cases, 0 AddressSanitizer errors, 58 flagged programs that differ as expected. By mode:
  JIT on 34,796 cases, `hotloop=1` 23,260, JIT off 22,400. Earlier campaigns of the same step on the series before the last two fixes
  (0015 thread-local scratch slot, 0013 start 0): 61,231 cases (series up to 0016) and 58,133 cases (up to 0017); 0 crashes, 0 failures. The first campaign did report failures: all came from the
  fuzzer's own expectations (nil and NaN keys expected to raise, addresses in logs), not from the VM, and were fixed in the generator.
- **Crate**: `cargo test -p pz-lua` and `cargo test -p pz-lua --no-default-features` pass (17 VM tests, the new one runs the
  game rules with the JIT on, off and hot); `cargo clippy -p pz-lua --all-targets -- -D warnings`, `cargo fmt -p pz-lua --check`,
  `cargo xtask check-deps` and `cargo xtask check-tree` are clean.

### Battery growth: what the shipped Lua and the mods use that no probe covers

100% of the battery is not 100% of the VM. Constructs with high counts and few or no probes:

- `string.format` with widths and precisions on text (`%-20s`, `%5.1f`, `%03d`): 138 `%f` and 206 `%d` sites in the game, 4
  probes each. Add a grid: flags x width x precision x value class (ties, huge, negative, integral) for `%d %i %u %x %X %o %c %e %f %g %s`.
- Number to text for the common range of in-game values (money, weights `0.1 .. 1000`, coordinates, percentages): a sweep of
  2,000 values through `tostring`, `..`, `%s`, `%.1f` and `%.2f`.
- `#` and `table.insert/remove/unpack/concat/sort` on tables that were filled, emptied and refilled in several ways (the length
  rule depends on the array capacity history): fill orders, `t[n] = nil` in every position, constructors with 1 to 70 items,
  `table.remove(t, pos)` for pos 0, negative and past the end, `table.insert(t, pos, v)` for pos 0, negative and past the end,
  `table.sort` with comparators that error, return non-booleans or are inconsistent.
- Error values and texts: the 1,745 `pcall` sites in the mods mostly look at the error text. A matrix of the 30 most common
  runtime errors (call nil, index nil, arithmetic on nil, compare, concat) with their exact game text and the position prefix.
- Call depth, string length and table size limits (the game's `Stack overflow`).
- `os.date`, `os.time` with fields, `os.difftime` (96 `os.time` sites in the mods) with the zone of the oracle run recorded.
- Unicode: `string.len/sub/upper/lower/byte/find` on 2-byte, 3-byte and 4-byte text, `%s` width on it, `tostring` of such a
  string, comparison `<` of non-ASCII strings.
- `string.find`/`match`/`gsub` with anchors, `%b`, `%f`, captures at the end, replacement `%0`..`%9`, empty matches.
- `tonumber` with base and edge texts (`" 0x10 "`, `"1e"`, `"١٢"`), `math.floor/ceil/fmod/modf/frexp/ldexp` on huge, tiny and
  negative values, `math.random` ranges and `randomseed` (the draw order is not matched on purpose).
- `load`/`loadstring` with chunk names (`@`, `=`, none) and the position prefix of runtime errors in each case.
- `coroutine.wrap` inside `pcall`, `yield` at depth, `coroutine.status` of every state, and the game's abort cases recorded as
  "host abort" so a harness knows not to compare them.
- `tostring`/`print` of tables with and without `__tostring`, `__index` on numbers and strings, `getmetatable("").__index`
  edits (the shipped Lua adds `string.split` etc. there).

### Not done / next

- The shim edits above (crate `library_shim.lua`, outside this step) and the host-layer `pcall` (E9).
- The `%g` digit rule and the six math probes, after the wider probe.
- `-0` keys, the call-depth limit, Unicode strings (design above).
- A length cache for the new `#` (6.1c).
- Seeds of the findings: none this step (the sanitizer and fuzzer runs below found nothing in the series).

## Step 6.1e: host layer, shim, cheaper tables and length (patches 0018 to 0023; 0014 and 0017 amended)

Role: implementer, Track C (inputs: the probe battery and its recorded outputs, `spec/lua-bridge/lua-java-bridge.md` E9,
`spec/lua-vm/unicode-strings.md`, our spike notes; no decompiled source, no shipped-Lua behaviour code). Date: 2026-11-04. Roadmap
step 6.1e. The VM work was done in `.local/spikes/luajit-patches/work` (one commit per patch, fixups folded into 0014 and 0017 with
`--autosquash`) and exported to `spikes/luajit-patches/patches/` and `crates/lua/luajit-patches/` (identical).

### Result

| | before (0001 to 0017) | after (0001 to 0020) |
|---|---|---|
| probe agreement, lenient (with the spike shim) | 732 of 751 | 732 of 751 (per group unchanged) |
| probe agreement, strict | 665 | 665 (the bare VM without shim: 577 to 578) |
| JIT on / `hotloop=1` / JIT off | identical | identical in every group |
| model check (20,000 rounds, 117,790 comparisons) | digest 734316933 | digest 734316933, 0 failures, all three modes |
| number text (199,955 cases), constructor order, hardening, modulo, rules, JIT sanity, shipped-Lua load (1,371 ok, 0 syntax errors) | clean | clean, identical |
| new regression test `tests/patch_length.lua.in` | n/a | 0 failures in the three modes; fails on the old build with the JIT on (see 0019) |

The probe battery did not move (the bare VM without the shim gains one probe, 623 to 624 lenient) because every change of this step is either behaviour-neutral (0018, 0020), a fix of a difference
the battery does not measure (0019, `assert`, chunk names, the three string rules taken from the Unicode spec), or on the host side (below). The remaining 19 probes of 6.1d stay as
classified there; the specs for math digits, call depth, `-0` keys, `os.time` and the coroutine rules had not arrived in
`spec/lua-vm/` when this step stopped (only `unicode-strings.md`).

### Patches of this step

| Patch | Files | Lines +/- | What | Why |
|---|---|---|---|---|
| `0018-order-block-layout` | `lj_obj.h`, `lj_tab.c`, `lj_record.c`, `lj_gc.c`, `lj_state.c`, `vm_x64.dasc` | 46 / 41 | The head and tail of the insertion order move from the table header into the block after the hash nodes (a table without a hash part shares the one in the global state); the bound of the live array keys moves into the 4-byte gap of the header | A table is 64 bytes again, as in stock. Memory of arrays is back to stock, records and hash tables keep the 8 bytes per node of the links |
| `0019-rawset-nil-record` | `lj_ffrecord.c` | 7 / 0 | The recorder leaves `rawset(t, k, nil)` of a key without a value to the interpreter, which does nothing (`lua_rawset`); the recorder used to add the key | Found by the new differential test: a table with holes reported another `#` in compiled code, because the extra key started a rehash that changed the array size |
| `0020-length-shortcut` | `lj_obj.h`, `lj_tab.c`, `lj_tab.h`, `lj_meta.c`, `lj_gc.c`, `lj_record.c`, `lj_ircall.h`, `vm_x64.dasc` | 185 / 31 | The dense flag and the guessed search (below) | `#t` on big arrays |
| `0021-string-rep-no-separator` | `lib_string.c`, `lj_ffrecord.c` | 4 / 20 | `string.rep` ignores a third argument (rule U5 of the Unicode spec: no Unicode needed) | stock treats it as a separator |
| `0022-no-g-class` | `lib_string.c` | 1 / 1 | `%g` is the letter g (U14) | stock has a `%g` class |
| `0023-trailing-nul-number` | `lj_strscan.c` | 1 / 0 | a number may end in NUL characters (U18) | stock rejects them |
| `0014` (amended) | `lib_base.c` | about 10 lines | `assert(false, v)` raises `v` unchanged, `assert(false)` raises `assertion failed` (stock: the position of the caller is put in front of a message, and the text has a `!`) | spec E9; was patched around in the host layer |
| `0017` (amended) | `lj_err.c` | about 8 lines | A chunk name that starts with `=` or `@` is printed as given (`=c:1:`, measured); any other name, and a chunk loaded without a name, is printed `[string "..."]` (`[string "x = = 1"]:1:`, measured by the b14 probe) | the host layer found `x = = 1:1:` |

### The dense flag (patch 0020) in one page

The rule of 0008 is a binary search that, on a table with holes, lands on one of several borders. For a table without holes there is
exactly one border, so a cache of it is exact. The flag is bit 31 of the array bound `amax` (the upper bound of the live array
keys, already kept by 0001 for the order). Meaning: elements 1 to amax-1 are all there and nothing is above amax; element amax
itself may be nil (a nil stored last). Whoever stores to `amax` with a plain assignment clears the flag, so the safe default is
"not dense". It is set in one place: after a resize, which scans the array part (the resize is linear anyway).

Kept by: a fill of element amax+1 whose predecessor is there (`ord_ainsert`, the same hook that keeps the order, called from the
interpreter's slow path, from compiled code through `lj_tab_ainsert_ok`, and from the C API); a nil stored over element amax (the
last one: the bound goes down by one), by the interpreter (`BC_TSETV`, `TSETB`, `TSETR` now send a nil over a value to C), by compiled
code (a call before an `ASTORE` of nil into an array: `lj_tab_aclear`) and by the C API. Dropped by: any other store of nil, any C API
overwrite of an array slot whose value is not known (`lj_tab_setint` and `ord_found` through `lj_tab_overwriting`), the collector
clearing a weak slot, a fill that is not the next element. `#t` uses the flag only when element amax is there and the next element is
inside the array part (so the hash part cannot matter); otherwise it runs the search.

The search itself (`tab_len_guess`) is for arrays whose size is 2^k or 2^k+1 (the sizes growing tables have) and is started from a
guess (the bound `amax`, or the hint of compiled code): the elements the search would read on its way to the guess are known without
reading any (the guess with its lower bits cleared and the next bit set, one per bit), so they are read together, compared with what
the guess predicts, and the real search continues from the first level where they differ. The result is the plain search's whatever the
contents. `jit.util.tabcheck` checks the flag's promise (holes in a dense array part); the fuzzer calls it after every program step.

Checks specific to this patch: `tests/patch_length.lua.in` (300 + 10 model sequences of up to 3,000 steps where `#t` must equal a
counter after every push, pop, middle insert, middle remove, clear, sort and string-key rehash; 300 border checks and 20 weak-table
checks; differential cases compiled against interpreted; and two digests of every length reported by 12,000 mixed sequences with
holes, recorded with the build before the flag, so the rule itself is pinned); 12,000 random sequences with `rawset`, `table.sort`,
middle inserts and removes compared build against build and mode against mode (same digest 811813107 in the three JIT modes and
in the build without the flag); new fuzzer operations (pop, raw push, push-push-pop) in the generated programs.

### Finding: the JIT changed `#t` of tables with holes (fixed by 0019)

The differential test (`rawset(t, k, nil)` among the operations) failed with the JIT on in the old series: the same operations gave
`#t` 5 interpreted and 7 compiled. The recorder inserted the missing key for a nil store, the interpreter did not, and the key took
the last free hash node, so the next insertion rehashed and resized the array part, which the length rule depends on. Not seen by the
earlier fuzzer because its `rawset` operations also stored values and its programs checked lengths mainly on sequences. Also noted,
not changed: with string keys in the same table the array capacity (and so `#t` with holes) depends on the string ids, i.e. on what
was interned before; the game has no such dependence. A table with holes and string keys is the only case.

### Costs (JIT on, `ljp bench`, milliseconds, median of 3 rounds, load average about 16; stock / before this step / now)

| case | stock | before | now | now / stock |
|---|---|---|---|---|
| `pairs` over 100k string keys x10 | 8.7 | 10.5 | 8.0 | 0.92 |
| `pairs` over a 1,000-entry table x2000 | 4.6 | 5.0 | 4.7 | 1.02 |
| `pairs` over an array of 1e6 x5 | 12.7 | 15.0 | 15.1 | 1.19 |
| string-key fill 200k + lookups x5 | 46.8 | 58.4 | 53.9 | 1.15 |
| 300k small objects | 24.4 | 27.0 | 26.3 | 1.08 |
| array fill + sum 1e6 x3 | 3.9 | 11.6 | 12.2 | 3.1 |
| `t[#t+1]` append 1e6 | 1.9 | 34.6 | 4.5 | 2.4 |
| `table.insert` 1e6 | 1.8 | 34.4 | 4.2 | 2.3 |
| delete + re-insert 20k string keys x20 | 8.2 | 9.1 | 9.5 | 1.16 |
| `%` 1e7 integers | 45.7 | 44.0 | 44.1 | 0.97 |
| `%` 1e7 floats | 7.9 | 62.3 | 62.1 | 7.9 |
| `tostring` of 300k fractions | 29.5 | 26.3 | 26.4 | 0.90 |
| `tostring` of 300k integers | 18.5 | 17.8 | 17.9 | 0.97 |
| concatenation with numbers 300k | 28.2 | 26.7 | 27.1 | 0.96 |
| method calls 3e6 | 1.1 | 1.1 | 1.1 | 0.98 |

Interpreter (JIT off): `t[#t+1]` append 1e6 43.5 ms before, 11.5 ms now (stock interpreted 35.4); `table.insert` 46.3 before, 14.5 now (stock 40.0); array fill + sum 33.7 before, 36.7 now (stock 19.6: the interpreter sends every store into an empty slot to C for the order).
Memory, `collectgarbage("count")` bytes per table (stock / before / now): empty 66.5 / 82.5 / 66.5; `{1,2,3}` 98.5 / 114.5 / 98.5;
`{x=,y=,z=}` 162.5 / 210.5 / 202.5; eight fields 258.5 / 338.5 / 330.5; array of 100 1,101.6 / 1,117.7 / 1,101.7; 100 string keys
3,140.6 / 4,180.6 / 4,172.6.

### Per-tick workloads after this step (step 2.7's benchmark, series up to 0020)

Microseconds per tick, medians of 7 interleaved repeats, load average 16 to 27 (other agents; the run is noisier than the one of the
earlier section, whose load was 6 to 7). C stock LuaJIT JIT on, D stock JIT off, E patched JIT on, F patched JIT off.

| workload | C | D | E | F | E/F | E/C | F/D |
|---|---|---|---|---|---|---|---|
| `events_tick` | 2.01 | 2.29 | 2.02 | 2.25 | 0.90 | 1.00 | 0.99 |
| `events_periodic` | 2.46 | 3.16 | 2.52 | 3.14 | 0.80 | 1.02 | 0.99 |
| `events_mods` | 431.8 | 563.7 | 438.6 | 548.3 | 0.80 | 1.02 | 0.97 |
| `timed_update` | 0.77 | 0.94 | 0.78 | 0.91 | 0.86 | 1.01 | 0.97 |
| `timed_lifecycle` | 5.28 | 5.44 | 5.80 | 6.08 | 0.95 | 1.10 | 1.12 |
| `ui_hud` | 12.1 | 15.4 | 11.2 | 15.5 | 0.72 | 0.92 | 1.01 |
| `ui_context` | 13.2 | 18.2 | 12.9 | 19.2 | 0.67 | 0.98 | 1.05 |
| `ui_inventory` | 108.9 | 175.7 | 112.0 | 174.4 | 0.64 | 1.03 | 0.99 |
| `ui_crafting_list` | 232.2 | 274.9 | 216.6 | 266.8 | 0.81 | 0.93 | 0.97 |
| `ui_combined` | 281.1 | 432.2 | 295.6 | 441.9 | 0.67 | 1.05 | 1.02 |
| `micro_pure` | 16.1 | 28.5 | 15.8 | 40.0 | 0.39 | 0.98 | 1.40 |
| `micro_bridge` | 99.1 | 120.6 | 99.0 | 119.9 | 0.83 | 1.00 | 0.99 |

JIT on is faster than the same build interpreted on all 12 (0.39 to 0.95); the cost against stock with the JIT is 0.92 to 1.10, inside
the spread of the repeats (the table's wide min-max ranges are in the raw file `.local/spikes/luajit-patches/` run log); `micro_pure`
interpreted is 1.40 of stock as in the earlier run.

### Looked at and not done (with the reason)

- **Inline append in compiled code** (what is left of the 2.3x to 3.1x): the order bookkeeping call `lj_tab_ainsert_ok` and the length
  call are both C calls that spill the registers of the loop. Inlining needs a new IR field for the array bound (a load, a guard that
  it equals the index minus one with the flag, a store of the new bound), its alias analysis in `lj_opt_mem.c` (calls change it, so a
  forwarded load must not cross one), the sink and snapshot code, and the same in the assembler for the length. About 120 lines in the
  most delicate files for a gain that only shows in pure append loops (the 12 per-tick workloads do not move). Not worth the risk
  now; the design above is the place to start.
- **Floating-point `%`**: the cost is the hardware's exact partial remainder (about 6 ns, latency bound; stock's inexact
  `a - floor(a/b)*b` is 0.75 ns). Exact alternatives: a double-double error-free product needs about 25 operations and equals the
  x87 cost, a fused multiply-add method needs hardware detection in the interpreter and the assembler, and an integer path covers only
  integer-valued operands, which already take the integer `%`. Kept.
- **Order links 8 bytes per node**: a singly linked order would make every unlink linear; a 16-bit link breaks on big tables; the
  node's `next` pointer (8 bytes in the 64-bit layout) could shrink to a 32-bit offset but every hash lookup in the interpreter and the
  assembler reads it. Kept.
- **`tostring` of an object with `__tostring` aborts the trace** (0011): the metamethod is called as a tail call by the recorder, so
  there is no place to convert a result that is not a string; recording needs a new continuation in the interpreter. Kept; a loop that
  calls it runs interpreted.
- **Number text and string-key building**: re-measured above, no regression (0.90 to 0.97 for number text; 1.15 to 1.16 for string keys,
  down from 1.25 before this step and 1.48 in the first prototype).

### Host layer and shim (crates, same step; details in the roadmap entry)

`pcall` with the four values, `coroutine.resume` with three and the `Internal Kahlua error` text, the exception object and
`instanceof`, written as Lua text compiled into `pz-lua` (`crates/lua/src/failure_report/`, not `.lua` files): a wrapper around the
stock `xpcall` whose handler records the traceback at the point of the error, so the success path stays the compiled fast path
(1e6 successful `pcall` of a small function: 0.5 ms with the JIT, 31 to 36 ms interpreted, 2.2x stock interpreted; a Rust
native `pcall` would be 160 ms and would abort traces). Of the 51 failing `pcall` cases of b14: 18 match in every value, 33 differ
only in the VM's own error wording (`attempt to index local 't' (a nil value)` against `attempted index: x of non-table: null`), which
needs a rewrite of the runtime error messages (below). Boot shim: `debug.setmetatable(0, {__index = {}})` and the members of 6.1d
(`string.sort`, `math.isBetweenInclusive`, `length2`, `length2sq`, `rangesOverlap`, `string.__index`, `coroutine.__index`) as real
functions; the behaviour of the five new ones is a natural-meaning guess, no recording says more than their names.

### What the Unicode spec asks for (not implemented; the plan)

`spec/lua-vm/unicode-strings.md` (rules U1 to U40, three oracle tables in `spec/lua-vm/expected/`): a string is a sequence of
UTF-16 units; `#`, `sub`, `byte`, `char`, `find`, `match`, `gsub`, `format` count units; `upper` and `lower` follow the full JRE case
mappings with context rules (final sigma, supplementary letters); `%a %l %u %d %w` follow Unicode properties as the JRE has them
(tables in `string-classes.tsv`); `string.char` casts to 16 bits; a source literal keeps the low 8 bits of each source character and
decodes the bytes as UTF-8 with the JRE's replacement rules (so raw `é` in a Lua file becomes unit 65533); the file reader decodes
UTF-8 to units and the writer encodes lone surrogates as `?`. Plan: keep strings as bytes in memory in a form where every unit has one
encoding (UTF-8 for units below 0x800, three bytes up to 0xFFFF, a lone or paired surrogate encoded as its own three bytes, so
equality, hashing, interning, `..`, `<` (unit order = byte order) and table keys stay as they are); one flag in the string object
"all units below 0x80" set at creation (one more `or` in the hash loop) so that ASCII strings keep today's cost and compiled code can
guard on it; unit-aware `len/sub/byte/char/rep/reverse/upper/lower` and a unit-aware pattern matcher in `lib_string.c` (the matcher
works on bytes today; `.`, sets, classes, position captures and `gsub` replacement need decoding), guards in `BC_LEN`, `IR_FLOAD
STR_LEN` and the string recorders; a lexer change for rules U20 to U22; conversions at the Rust boundary (`Value::Str`, bridge strings,
`getFileReader`). About 700 lines in C and assembler plus the bridge and tests; case tables generated from the oracle tsv files. Two
days of work for one implementer with the sanitizer and fuzzer rerun; not started in this step.

### Specs that arrived in `spec/lua-vm/` while the step ran, and what each needs (none built yet except the three string rules)

| Spec | What it fixes | What it needs from the VM | Size and risk |
|---|---|---|---|
| `table-keys.md` K3 | `-0` and `0` are different table keys; a `-0` exists only as a compile-time constant (K1, already so since 0012) | Key equality by bit pattern for zero in `lj_tab_get/set`, in the number-key paths of `BC_TGETV/TSETV/TGETR/TSETR` (the int check `cvttsd2si`, `cvtsi2sd`, `ucomisd` accepts -0), and in the recorder's key narrowing (a guard on the sign bit) | about 60 lines in assembler, C and recorder; one probe; the order patch (0001) and the array fast paths are in the way |
| `table-keys.md` K4 | NaN is an ordinary key (stored, read back, visited by `pairs`; all NaNs are one key). **This contradicts the NaN half of patch 0015** (accepted and forgotten), which was inferred from one probe | NaN-aware equality in the generic hash chain, one canonical NaN for the hash, `lj_tab_next` over it, the recorder's `!NaN` guard on loads and stores with number keys instead of the abort/constant `nil` | about 40 lines; the model check, the fuzzer and `patch_rules` expect the old rule and must change with it |
| `error-texts.md` X1 to X13 | 208 error values: no position prefix, `attempted index: k of non-table: null`, `Object tried to call nil in <name>`, `__add not defined for operands in <name>`, `__lt not defined for operand`, library argument texts (`missing argument #N to 'f'`, `bad argument #N to 'f' (double expected, got nil)`), Java class names, traceback frames `at name:line` | A rewrite of the message formatting in `lj_err.c`, `lj_meta.c`, `lj_debug.c` and the library argument checks (`lj_lib_check*`), the Java class suffix from the host layer, function naming by the host rules | the largest item after Unicode; ties the host layer `pcall` to exact text: today 33 of the 51 b14 cases fail only on this |
| `math-functions.md` M1 | `sin cos tan exp log log10 tanh pow` return the double of the JRE's *intrinsic* `Math` routines, which is neither fdlibm nor the C library for a share of the inputs | A port of the JRE's x86-64 routines (or a table-driven correction); fdlibm or libm agree on only part of the samples (`math-results.tsv`, 1,850 rows) | not reproducible by libm; decide whether a last-digit difference is acceptable or port the intrinsics |
| `os-time-date.md` T1 to T13 | `os.time`, `os.date`, `os.difftime`: UTC calendar with Julian rules before 1582-10-15, lenient fields, int32 casts, `%c` in the machine zone, unsupported conversions print `null` | A library: C in the VM, or Lua in the boot shim (the shim is the cheaper place; the calendar maths is about 150 lines), not a LuaJIT patch | one day with the expected tsv as the test |
| `unicode-strings.md` U1 to U40 | UTF-16 unit strings | the plan above; rules U5 (`string.rep` ignores the third argument), U14 (`%g` is the letter g) and U18 (a number may end in NUL) were taken out as 0021 to 0023 because they need no unit semantics | about 700 lines |

### Not done / next

- Everything in the table above; the call depth and coroutine rules have no spec yet.
- The VM's runtime error texts (`attempted index: x of non-table: null`, `Object tried to call nil in <function>`, `__add not
  defined for operands in <function>` and the others of E9): 33 of the 51 `pcall` cases and 67 battery probes agree only leniently.
  Needs the rule for the function name in the messages from a spec (the b14 cases show the label of the probe, not a Lua name).
- Inline append and the `%` fast path: judged above.
- Seeds of findings: the JIT/interpreter difference of `#t` (fixed, 0019); the string-id dependence of the array capacity of tables
  with string keys and holes (open, not observable in the game).


## Step 6.1f: error texts, call depth, `-0` and NaN keys, `os.time`, math (patches 0024 to 0027; 0015 amended)

Role: implementer, Track C (inputs: `spec/lua-vm/error-texts.md`, `table-keys.md`, `call-depth.md`, `coroutines.md`, `os-time-date.md`,
`math-functions.md` and their expected tables, the probe battery and its recorded outputs, our spike notes; no decompiled source, no
shipped-Lua behaviour code). Date: 2026-11-05. Work tree `.local/spikes/luajit-patches/work` (one commit per patch), exported to
`spikes/luajit-patches/patches/` and `crates/lua/luajit-patches/` (identical apart from the README). `os.time`/`os.date` were built
by a second session (a sub-agent of the same role) in the boot shim.

### Result

| | before (0001 to 0023) | after (0001 to 0027) |
|---|---|---|
| probe agreement, lenient | 732 of 751 | **734** |
| probe agreement, strict | 665 | **734** (every lenient match is now exact) |
| JIT on / `hotloop=1` / JIT off | 732 / 732 / 732 | 734 / 734 / 734 |
| model check (20,000 rounds, 117,790 comparisons) | digest 734316933 | digest 734316933, 0 failures, three modes |
| shipped-Lua load check (1,395 files) | ok 1,371, syntax errors 0 | ok 1,371, syntax errors 0 |
| sanitizer build (ASan + UBSan), whole suite | 0 errors, 56 sites | 0 errors, 0 assertion failures, the same 56 sites |

Per group (lenient = strict now; `all_surface`, probes, before lenient / before strict / after):

| group | probes | before lenient | before strict | after |
|---|---|---|---|---|
| number to string | 121 | 121 | 118 | 121 |
| string to number, coercion | 48 | 48 | 41 | 48 |
| format and tostring | 91 | 91 | 77 | 91 |
| table iteration order | 25 | 25 | 23 | 25 |
| table length, insert, remove, select, unpack | 41 | 40 | 40 | 40 |
| table.sort | 13 | 13 | 12 | 13 |
| string library and patterns | 63 | 60 | 53 | 60 |
| math | 34 | 28 | 19 | 28 |
| globals and libraries | 150 | 149 | 145 | 149 |
| syntax | 81 | 81 | 80 | 81 |
| metatables | 30 | 29 | 25 | 30 |
| errors, coroutines, closures, load | 52 | 45 | 31 | 46 |
| other | 2 | 2 | 1 | 2 |
| **all** | 751 | 732 | 665 | **734** |

The 67 probes that matched only leniently (error pairs with different texts) are exact now. The 17 that still differ: 4 Unicode strings
(step 6.1g), 6 math last digits (accepted, below), 1 `os.time` (the spike shim has no `os.time` of the boot shim; the crate test reproduces all
252 lines of the oracle table), 3 that belong to the host layer (`pcall(error, {code=7})`, `pcall(error, 42)`, `pcall(5)`: four values, the spike runs
no `pcall` wrapper), 3 coroutine cases (`wrap` error propagates and `yield across metamethod` abort the game's host run, so there is no result;
`yield across pcall`, below).

### Patches of this step

| Patch | Files | Lines +/- | What | JIT |
|---|---|---|---|---|
| `0015-nil-key` (amended) | `lj_meta.c`, `lj_tab.c`, `lj_tab.h` | 15 / 2 | Only the nil half is left: `t[nil] = v` is accepted and forgotten. The NaN half (inferred from one probe) is gone; K4 of the table-keys spec says NaN is an ordinary key | recorder unchanged |
| `0024-function-names-for-error-texts` | `lj_parse.c`, `lj_lex.[ch]`, `lj_obj.h`, `lj_debug.[ch]`, `lib_debug.c`, `lj_bcread.c` | 75 / 4 | The parser remembers the game's name of a function in the debug info of its prototype (4 bytes of the old gc64 gap hold the offset): the last part of a declared name; for a function written in an expression the name of the register just below it, i.e. an active local variable or a string constant loaded right before (`P("label", function() ... end)` is `label`; `local up; (function() ... end)()` is `up`; a function in a table constructor has none). `debug.getinfo(f, "n").gamename` reads it | none |
| `0025-runtime-error-texts` | `lj_err.[ch]`, `lj_meta.c`, `lj_state.c`, `lj_errmsg.h`, `lib_base.c`, `lib_string.c`, `lj_strfmt.c`, `lj_carith.c` | 321 / 87 | The error texts of X1 to X13, X9 and X11 included: no position prefix, the exception class at the end of the text (`java.lang.RuntimeException`, `ClassCastException` with the module sentence, `NullPointerException`), operand texts the way the game writes them (`null`, `1.0`, `print`, `table 0x...`), `Object tried to call nil in <name>` (empty text for a tail call of nil), `tried to call nil` for unary minus and generic `for`, `__lt`/`__le` named by the operator written, argument errors by function (`missing argument`, `bad argument ... (double expected, got nil)`, `Not enough arguments` for the functions that count first and for `math`, `Expected a table`, class-cast text for table arguments of `setmetatable`, `rawget`, `unpack`, null-pointer text for `table.insert(nil)` and `string.rep()`), the `java.lang.RuntimeException:` prefix of the pattern functions, `Can not yield outside of a coroutine`, `argument must be a coroutine` / `a lua function` (and `coroutine.create` refuses native functions) | errors raised from compiled code exit to the interpreter first; `err_prepare` sets the stack base the same way before any text is made |
| `0026-call-depth-limit` | `lj_state.c`, `lj_snap.c`, `lj_state.h`, `lj_errmsg.h` | 65 / 3 | The stack-overflow check traps at a guard (`L->maxstack` moved down) that is moved on after each trap by the number of frames still allowed times the smallest frame size, so the frames are counted only when the guard is crossed (a few dozen times per descent, never per call). More than 996 frames (a `pcall` is a frame of its own, as `pcall` is a native function in the game): `Stack overflow java.lang.RuntimeException`. The guard is set again after an error, after the collector shrinks a stack and after a trace exit restores frames | the trace stack check reads the same `maxstack`; the edge in compiled code is 990 to 1,000 against 992 interpreted (a trace checks once for its frames) |
| `0027-negative-zero-and-nan-keys` | `lj_obj.h`, `lj_tab.c`, `lj_meta.c`, `lj_parse.c`, `lj_record.c`, `lj_asm_x86.h`, `vm_x64.dasc` | 82 / 36 | `-0` is not an integer index (`lj_num2int_cond`), number keys are compared by their bits in the C table code, in the interpreter (`TGETV`/`TSETV` test the sign of a zero index) and in compiled code (`HREF` compares 64 bits; the guarded number to integer conversion of an index refuses `-0`); a NaN key is stored as one canonical NaN and found again; the parser keeps a literal `-0` as minus zero | the recorder leaves NaN keys to the interpreter and guards number keys against NaN |

### Boot shim and crate changes (same step)

- `os.time`, `os.date`, `os.difftime` in `crates/lua-api/src/boot/time_library.rs` (Lua text compiled in): all 252 lines of the oracle table, `%c` under
  `TZ` UTC, New York and Adelaide in child processes (`crates/lua-api/tests/os_time_date.rs`). `os.clock` stays absent (T1). `os.time()` has whole seconds only until the engine has a
  millisecond clock; the week numbers `%U %W %V` were measured at one moment only (`spec/QUESTIONS.md`, `lua.vm.os.date-details.001`).
- `math.fmod` and `math.ldexp` follow M4 and M5 (180 of 180 pairs each); `debug.setmetatable(true, ...)` so a boolean indexes to nil (X3).
- `failure_report/rules.rs`: the exception class is read from the end of the text (`ClassCastException`, `NullPointerException`,
  `StringIndexOutOfBoundsException`), `coroutine.resume` strips the class from a VM text (Y13), traceback frames of Lua functions use the game's name or `null`.
  `crates/lua/tests/pcall.rs`: the 22 former "wording differs" b14 cases are exact (second value, first traceback line, exception text) in the three JIT modes.
- `crates/lua-api/tests/math_digits.rs`: the 1,850 rows of the math table as a documented-difference test (below).

### Math digits: accepted difference (decision)

The game returns the JRE's intrinsic `Math` results; fdlibm and the C library reproduce them on all but some inputs, and the intrinsics cannot be ported without copying GPL
code. Decision (coordinator, under the owner's delegation, 2026-11-04): last-digit differences are accepted; no fdlibm port. Against the 1,850 recorded rows, `abs ceil floor sqrt fmod ldexp deg rad asin acos pow ^ exp log tan cos tanh`
agree on every row; `cosh` differs on 10 of 57, `sinh` 8 of 57, `atan2` 23 of 180 (the game's value is fdlibm's), `log10` 4 of 57, `atan` 2 of 62, `sin` 1 of 57. The test pins these
counts; the six battery probes at `%.17g` stay in the "differs" list.

### Found on the way

- Stock LuaJIT: `math.floor()` with no argument inside a compiled loop returns a stale stack slot instead of raising (the recorder of `math.floor`/`math.ceil` does not look at the
  argument count); not in the series, noted for the test (`patch_errors.lua.in` uses `math.sqrt()` for the same shape).
- Patch 0012 made `-x` equal to `0 - x` but left a literal `-0` as plus zero (the parser avoided folding to minus zero because its constant table treated `-0` and `0` as one key).
  K1 says a literal is minus zero; 0027 fixes this together with the key rule.
- The sanitizer's `checkmclim` assertion fired in the first version of the guarded index conversion (too much machine code between two checks); fixed.

### Not done (with the reason)

- **K1, run-time part:** results of `x * -1`, `math.floor(-0.5)`, `math.ceil(-0.5)`, `-4 % 2` are `-0` here and `+0` in the game. Since 0027 a `-0` is a different key, so
  `t[math.ceil(-0.5)]` misses `t[0]` here. The fix is a normalising `+0` after each multiplication, division, modulo and rounding in the interpreter and in the recorder
  (the fold rule `x + 0 -> x` must not remove it); about 40 lines and a cost on every floating-point operation. Needs a decision and a measurement before it is built.
- `BC_TGETR`/`BC_TSETR` (loop-index fast paths) do not test for `-0`: only `for i = -0, n` can reach them.
- **Coroutine rules Y7, Y10, Y11, Y14:** `yield` inside `pcall` never suspends in the game; an `error` inside a coroutine skips one `pcall`; a native function called last in a
  coroutine raises a null-pointer text; a yield in a native callback stops the script. LuaJIT's `pcall` and `yield` share the frame mechanism of the interpreter and the trace exits, so
  these need the rewrite of `ff_pcall`/`ff_coroutine_yield` in `vm_x64.dasc`, `lj_err.c` unwinding and `recff_pcall`. Plan: a `FRAME_PCALL` walk in `ff_coroutine_yield` that raises
  `Can not yield outside of a coroutine` when the coroutine's own frames hold a protected call (Y7, about 20 lines of assembler); Y10 to Y14 are defects of the game that abort or
  skip frames (two abort the host run, so there is no result to match) and stay recorded outcomes, not copied.
- Recursion through metamethods and library callbacks (D3): limited by the C call depth (200) here, by the Java stack in the game (590 and 330 levels); the edges are unstable in the game.
- `string.len(number)` (`__len not defined`) and `string.len(table)` (0): `string.len` is Lua code inside LuaJIT (`LJLIB_LUA`), a change needs the regenerated `buildvm_libbc.h`.
- Unicode strings: step 6.1g. Estimate from `unicode-strings.md`: about 700 lines of C and assembler plus the bridge and tests (U1 to U9, U10, U11 case tables generated from
  the oracle tables, the lexer rules U20 to U26, the pattern matcher over units), two days with the sanitizer and the fuzzer rerun; the one-flag-per-string design of the 6.1e plan stands.

## Step 6.1g: run-time `-0` and Unicode strings (patches 0028 to 0034)

Role: implementer, Track C (inputs: `spec/lua-vm/table-keys.md` K1, `unicode-strings.md` U1 to U40 and the expected tables, the probe battery and its
recorded outputs, our spike notes, and a dump made by a small Java program of ours on the oracle install's own JRE; no decompiled source, no shipped-Lua
behaviour code). Date: 2026-11-05. Work tree `.local/spikes/luajit-patches/work` (one commit per patch), exported to `spikes/luajit-patches/patches/` and
`crates/lua/luajit-patches/` (identical apart from the README).

### Result

| | before (0001 to 0027) | after (0001 to 0034) |
|---|---|---|
| probe agreement, lenient / strict | 734 / 734 of 751 | **738 / 738** |
| JIT on / `hotloop=1` / JIT off | 734 / 734 / 734 | 738 / 738 / 738 |
| model check (20,000 rounds, 117,790 comparisons) | digest 734316933 | digest 734316933, 0 failures, three modes |
| shipped-Lua load check (1,395 files) | ok 1,371, syntax errors 0 | ok 1,371, syntax errors 0 |
| sanitizer build (ASan + UBSan), whole suite | 0 errors, 56 sites | 0 errors, 0 assertion failures, the same 56 sites |

Per group (lenient = strict): string library and patterns 60 to **63** of 63, table length, insert, remove, select, unpack 40 to **41** of 41 (the `#` probe of a
non-ASCII string), every other group unchanged. The 13 probes left: 6 math last digits (accepted), 1 `os.time` (the spike shim), 3 host-layer `pcall` cases, 3 coroutine
cases (6.1h).

### Patches

| Patch | Files | Lines +/- | What | JIT |
|---|---|---|---|---|
| `0028-no-negative-zero-at-run-time` | `vm_x64.dasc`, `lj_asm_x86.h`, `lj_opt_fold.c`, `lj_vmmath.c`, `lj_ircall.h`, `lj_meta.c`, `lj_parse.c`, `lj_strscan.c`, `lj_jit.h`, `lj_trace.c` and 4 more | 89 / 28 | K1: after a multiplication, division, remainder, `math.floor/ceil/modf/pow/atan2/fmod` and a text converted to a number the result gets `+ 0.0` (turns -0 into +0, changes nothing else). Interpreter: two instructions after `mulsd`/`divsd`, in `vm_mod`, in `vm_round` (floor, ceil, trunc), after the `pow`/`atan2`/`fmod`/`modf` calls. Compiled code: the same add after `MULSD`/`DIVSD`, after `ROUNDSD` and in the inline remainder (a new constant `LJ_K64_ZERO`), `pow` and `atan2` are called through wrappers that normalise, constant folds normalise (a fold of two constants at run time), and five rewrites that could make -0 are gone (`x*1`, `x/1`, `x*-1`, `x/-1` into a copy or a sign flip, `x*2` into `x+x`, `x^1` into `x`). The parser keeps folding constant expressions to -0 (`0 * -1`, `-1 % 1` are -0 as the spec says: the old avoidance of a folded -0 is gone) | trace exits unchanged; narrowed integer arithmetic gives +0 by itself |
| `0029-string-units-flag-and-length` | `lj_str.[ch]`, `lj_obj.h`, `lj_lex.c`, `lj_ir.h`, `lj_record.[ch]`, `vm_x64.dasc` | 142 / 6 | The in-memory form (a unit is 1 to 3 bytes) and the helpers (decode, put, count, offset); the high bit of `GCstr.reserved` is set at creation when a unit is 128 or more (the lexer's word number keeps the low bits); `BC_LEN` tests it and calls `lj_str_units`; the recorder emits a guard (new FLOAD field `STR_FLAGS`, one unsigned compare) before it trusts the byte length, and aborts the recording when the string is not ASCII | guard per string; a trace recorded on ASCII text exits when other text comes |
| `0030-string-units-sub-byte-char` | `lib_string.c`, `vm_x64.dasc`, `lj_ffrecord.c` | 72 / 24 | `byte`, `sub` count and cut units; `char` is the Java cast (U2); the interpreter's fast functions leave non-ASCII to the library functions (a test of the flag; `char` fast path only up to 127); the recorders guard (range) or guard the argument (`char`: unsigned compare with 127) | as 0029 |
| `0031-string-units-case-and-reverse` | `lj_str.[ch]`, `lj_buf.c`, `lj_unitab.h` (generated) | 1,108 / 0 | `upper`/`lower` by code point with the JRE's full mappings, final sigma, pairs; `reverse` as the JRE's; tables generated by `analysis/gen_unicode_tables.py` from the dump (checked against the recorded tables: 0 differences) | the recorders call the same C functions, unchanged |
| `0032-string-units-patterns` | `lib_string.c` | 149 / 55 | The matcher decodes units (single match, sets, ranges, classes, `%b`, `%f`, expansions step back one unit), positions and captures count units, `find` plain and its start position, `gsub` copies whole units; the ASCII path has one test per character | patterns are not recorded |
| `0033-string-units-format` | `lj_strfmt.c`, `lj_ffrecord.c` | 41 / 23 | `%s` width and precision by units, `%c` makes a unit; the recorder guards the plain `%c` shortcut | |
| `0034-string-literal-text` | `lj_lex.[ch]`, `lj_str.[ch]` | 151 / 22 | The lexer reads units; a character in a literal is cut to 8 bits, a lone surrogate is `?`; the literal's bytes are decoded as UTF-8 the way the JRE does; a BOM is no longer skipped (the character 65279 is an index error); the character 287 ends the source; character tables are only used for ASCII | none |

### Rust side

`crates/lua/src/units.rs` (public as `pz_lua::units`): `encode_text`/`decode_text` (a pair of surrogate units is one `char`, a lone surrogate is `?`), `encode_file` (UTF-8 with
U+FFFD for each malformed part, BOM kept) and `decode_file`. `Value::text`, `Value::as_text`, bridge text arguments and results, VM error messages and `Lua::load` use them;
`Lua::load_file_bytes` is the entry for the bytes of a Lua file (used by the boot runner and the stdlib loader). `Value::Str` holds VM bytes.

### Tests and checks of this step

- `tests/patch_negzero.lua.in`: 44 forms x 20 operands (18,480 results), constants that stay -0, string operands, table keys from computed zeros, a trace that
  meets -0; digest 880204437 identical in the three modes.
- `tests/patch_units.lua.in` (6,262 checks per mode, digest 616396284 in all three): `#`, `sub`/`byte` on 12 strings x 15 x 15 positions against a model on unit lists, `char` (29 cases of the spec),
  `upper`/`lower` of all 65,536 units against `expected/string-{upper,lower}.tsv`, the final sigma on the 40 contexts of the JRE dump, `reverse` (13 cases), patterns (about 40), the classes
  `%a %c %d %l %p %s %u %w %x` and capitals on all 65,536 units (0 differences), `format` widths, the lexer (the escapes, raw characters, lone surrogates, BOM, 287, 288), and the JRE's UTF-8 decoder
  on the 6,658 recorded lines (about 147,000 sequences, 0 differences). Loops start with ASCII strings and meet other text, so a compiled trace exits through a guard.
- `pz-lua` `tests/unicode.rs` (5) and `tests/vm.rs` (run-time zero, three modes); `units.rs` has 7 unit tests.
- Fuzzer (`tests/fuzz_tables.lua.in`): new part `units` (random unit lists with lone and paired surrogates, NUL, 128, 2047, 2048, 65535 through every string function, checked against a
  model on the list; random literals and escapes), and the parse part now inserts multi-byte text. Sanitizer build, whole suite: 0 AddressSanitizer errors, 0 assertion failures, the same 56 UBSan sites.
  Campaign 1 (patches as first built): 11 minutes, 4 workers, 44 slices, 98,884 cases (18,483 `units`), 3.16 million model operations, 0 crashes, 0 failures (57 differences in programs that depend on undefined behaviour, as before).
  Campaign 2 (final patches, sanitizer build `g3-asan`): 5.5 minutes, 4 workers, 24 slices, 50,442 cases (9,420 `units`), 1.62 million model operations, 0 crashes, 0 failures (31 undefined-behaviour differences).
  `patch_length.lua.in` (weak-table borders after a collection) fails in about 1 of 25 runs, in the build before this step as well (1 of 25 with 0001 to 0027): the collector's reach into stale stack slots, not a result of these patches.

### Costs (JIT on, `ljp bench`, medians of 3 rounds of 5, ms, pinned core, load average 12 to 17: noise is 10% to 20%)

| case | 0027 | + 0028 | + 0029 to 0034 |
|---|---|---|---|
| float multiply, independent, 2e7 | 10.0 | 10.6 | 10.7 |
| float multiply, each depends on the one before, 2e7 | 11.4 | **22.7** | 22.8 |
| float divide 2e7 | 15.1 | 15.0 | 15.2 |
| dot product and length 5e6 | 8.0 | 8.3 | 8.3 |
| `math.floor` + `math.ceil` 2e7 | 20.2 | 21.8 | 21.8 |
| string ops on ASCII: `#`, `sub`, `byte`, `upper`, 3e6 | 40.0 | 39.7 | 45 (+15%) |
| `find` and `gsub` on ASCII text, 5e5 | 120 | 118 | 146 (+23%, before the last tuning 183) |
| string creation and concatenation 3e6 | 29.5 | 24.1 | 22.8 to 32.7 (noise) |
| the same string ops on non-ASCII text, interpreter, 5e5 | 6.2 (wrong answers) | 6.2 | 49 (decoding and counting units) |

Per-tick workloads: see `docs/performance/parity-cost.md`.

### Not done / left

- Addition and subtraction keep an IEEE -0: `nzc - 0` and `nzc + nzc` with a copied constant -0 are -0 here and +0 in the game (the owner asked for the add only after the operations
  that make -0 from other values; a -0 value exists only as a constant). `math.ldexp` underflow and `math.sqrt`/`sin` of a copied -0 stay IEEE.
- The error texts for source characters 257 to 286 are the generic "unexpected symbol" text; the game names the token whose number equals the character (spec U25). Characters 128 to 255, 287 and 288 and up are exact.
- The final-sigma word rule approximates the JRE's word iterator (letters, digits, marks, format characters and `_` stay together; `'`, `.` and `-` join two of them): equal on 40 contexts, not proven for all text.
- Case mapping of the Turkish and Lithuanian locales is not done (the oracle machine is en_US).
- `getFileReader`/`getFileWriter` as Lua functions are not built; the byte rules are in `pz_lua::units`. The string buffer library (`string.buffer`) is not reachable from scripts and counts bytes.
- The sanitizer does not cover the assembly and the traces; the new recorder guards are covered by the compiled-against-interpreted tests only.

## Step 6.1h: coroutine rules Y1 to Y14 (patches 0035 to 0044)

Role: implementer, Track C (inputs: `spec/lua-vm/coroutines.md` and `expected/coroutines.tsv`, `error-texts.md`, `call-depth.md`, the probe battery and its
recorded outputs, the bridge spec E9 and the b14/b15 records, our spike notes; no decompiled source, no shipped-Lua behaviour code). Date: 2026-11-05. Work tree
`.local/spikes/luajit-patches/work` (one commit per patch), exported to `spikes/luajit-patches/patches/` and `crates/lua/luajit-patches/` (identical apart from the README).

### Result

| | before (0001 to 0034) | after (0001 to 0044) |
|---|---|---|
| probe agreement, lenient / strict | 738 / 738 of 751 | **741 / 741** |
| JIT on / `hotloop=1` / JIT off | 738 / 738 / 738 | 741 / 741 / 741 |
| group "errors, coroutines, closures, load" | 46 of 52 | **49 of 52** |
| recorded coroutine calls (c01 60, c02 32, c03 31) against `expected/coroutines.tsv`, `crates/lua/tests/coroutines.rs`, three JIT modes | not run | **122 of 123 equal** (see below) |
| model check (20,000 rounds, 117,790 comparisons) | digest 734316933 | digest 734316933, 0 failures, three modes |
| `patch_coroutines.lua.in` (new) | n/a | 0 failures, digest 1208271417 identical in the three modes |
| sanitizer build (ASan + UBSan), whole suite | 0 errors, 56 sites | 0 errors, 0 assertion failures, the same 56 sites |

The 10 probes left: 6 math last digits (accepted), 1 `os.time` (the spike has no boot shim), 3 host-layer `pcall` probes (`pcall(error, {code=7})`, `pcall(error, 42)`,
`pcall(5)`: the four values of the host's `pcall` wrapper exist only in `pz-lua`; its `tests/pcall.rs` reproduces all the recorded b14 cases, the spike runs no wrapper). The three
coroutine probes are exact: `yield across pcall` (Y7), and the two that abort the game's host run, `coroutine.wrap error propagates` and `yield across metamethod`, now abort the
spike's probe run too (`host-abort: Internal Kahlua error - coroutine changed in pcall` and `host-abort: error - call stack depth changed. java.lang.RuntimeException`, as recorded;
the spike's runner records an abort and goes on, as the game's does).

Fuzzer (`tests/fuzz_tables.lua.in`, new part `coro`) on the sanitizer build `y4-asan`: 10 minutes, 4 workers, 40 slices (JIT on / every loop compiled / off), 107,792 cases of which 16,974 coroutine
and `pcall` mixes, 2.9 million model operations, 0 failures, 0 crashes, 0 AddressSanitizer errors, 0 assertion failures; 50 differences in programs that depend on undefined behaviour (as in the
campaigns of steps 6.1e to 6.1g). The whole `run_tests.sh` suite under the sanitizer: 0 errors, the same 56 UBSan sites.

### What the game does, as built (the model behind the patches)

- **A yield does not suspend** inside a protected call (Y7), inside a metamethod handler or the iterator function of a generic `for` (Y14: the error `Can not yield outside of a
  coroutine`, raised in the coroutine, kills it like `error()`), and a yield inside a function that a library function called (a `gsub` replacement, `__tostring`) stops the
  script (no error value, no `pcall` catches it). The fast `yield` asks `lj_ffh_yield_verdict` (a walk over the coroutine's own frames: protected-call frames, continuation
  frames of metamethods but not the stitching ones, a call made by `ITERC`, a C call boundary).
- **A coroutine that dies of an error raised by a native function** (`error()`, library and bridge errors; the interpreter's own errors, such as indexing nil, are the other kind
  and `resume` returns them normally, Y13) makes `resume` return `false, "Internal Kahlua error - coroutine changed in pcall"` (b15 saw exactly this at the top of a script) and
  spoils the nearest protected call. The measurements of c02 fit one rule: the spoiled call does not catch what is raised inside it (the error goes to the next `pcall` out), and when
  its function returns normally it raises `error - call stack depth changed.` for the next one out, from the call's own frame (so the traceback starts at `pcall`). With no second
  `pcall` the host's call gets it (the script stops, c02 #1). The host's own call counts as a protected call (b15: "the scenario never finished"). The mark is a pair (thread, frame
  offset) in the global state; `err_unwind`/`finderrfunc` skip a marked frame, the VM return of a protected call (`vm_returnp`) and `lua_pcall` raise.
- **A native function called last by the first function of a coroutine** ends it with `Cannot read field "restoreTop" because "callFrame" is null` (returned by `resume` like a VM
  error; this is what the battery probe `coroutine status values` had recorded and patch 0014 had attributed to `status`); a tail-called `yield` there acts as the return. A
  `resume` that is the last action of a function a `pcall` called raises `Cannot read field "prototype" because "closure" is null` in the `pcall` instead of returning (all the
  tail-called `return co.resume(c)` cases of c01/c02), for an `error()`-class failure from the spoiled call's return so it escapes the spoiled call.
- `resume` of a running coroutine raises (Y12), `type(co)` is `coroutine`, `gsub` reads a table argument raw.

### Patches

| Patch | Files | Lines +/- | What | JIT |
|---|---|---|---|---|
| `0035-yield-in-protected-call` | `vm_x64.dasc`, `lib_base.c`, `lj_dispatch.h` | 39 / 1 | the fast yield calls `lj_ffh_yield_verdict`, which walks the coroutine's frames and refuses when one is a protected call (the fallback raises the error) | yield is not recorded (stitched) |
| `0036-yield-outside-a-plain-resume` | `lib_base.c`, `lj_err.[ch]`, `lj_api.c`, `lj_obj.h`, `lua.h`, `vm_x64.dasc` | 88 / 10 | verdict also refuses metamethod continuation frames (not `lj_cont_stitch`) and `ITERC`-called frames; a yield from a C-called function in a coroutine is a halt (`lj_err_halt`: `LUA_ERRHALT`, skipped by every protected frame, ends at the host call with a marker value; `lua_ishalt`, `lua_halt`); the coroutine's death is passed up by `lj_ffh_coroutine_died` | none |
| `0037-failed-coroutine-spoils-the-nearest-protected-call` | `lj_err.[ch]`, `lib_base.c`, `lj_api.c`, `lj_obj.h`, `lua.h`, `vm_x64.dasc` | 142 / 5 | `LUA_ERRCORO` (death by a native function's error), `lj_err_poison`, skip rules in `err_unwind`/`finderrfunc`, raise at `vm_returnp` and in `lua_pcall` | traces never hold both a protected call's return and a resume |
| `0038-resume-of-a-running-coroutine-raises` | `lib_base.c` | 5 / 8 | Y12 | none |
| `0039-native-tail-call-ends-a-coroutine-badly` | `vm_x64.dasc`, `lj_err.[ch]`, `lj_record.c`, `lj_obj.h`, `lj_state.c`, `lj_errmsg.h`, `lib_base.c` | 78 / 12 | a per-thread flag set by `CALLT` from a thread's first frame to a native callee (vararg bodies too), checked where the first frame returns; tail yield; the recorder refuses such a tail call from a trace's root frame; `coroutine.status` of the running coroutine answers `running` | the refusal blacklists function-entry traces that end with a native tail call and begin at the root frame |
| `0040-failed-resume-that-a-protected-call-called-raises` | `lib_base.c`, `vm_x64.dasc` | 10 / 1 | R1 | none |
| `0041-gsub-table-is-read-raw` / `0042-type-name-of-a-coroutine` | `lib_string.c` / `lib_base.c` | 1 / 1 each | raw read; `type` | none |
| `0043-spoiled-call-follows-the-resume-chain` | `lj_err.c`, `lj_obj.h`, `lj_state.c`, `vm_x64.dasc` | 35 / 3 | a `parent` pointer set by resume; the spoiled call is looked for through the resumers; the engine chunk's wrapper counts as the function's last action | none |
| `0044-engine-functions-are-native-to-coroutine-create` | `lj_err.[ch]`, `lib_base.c` | 5 / 3 | `coroutine.create` refuses `=pzr-engine` functions | none |

### Host layer and crate changes (same step)

- `pz-lua`: `LuaError::Halted` (a stopped script: `Lua::call` and friends return it; a closure that gets it from a nested call and returns it halts the outer script again, `Outcome::Halt`),
  `FailureKind::Halted`; `failure_report/rules.rs`: the `coroutine.resume` wrapper no longer decides the message (the VM does), keeps the argument count, raises the null-pointer error
  for a `resume` that was the last action of a protected call's function (`getinfo(2).func == xpcall`; the same rule the VM has in 0040, which the wrapper hides), names the library's functions
  `coroutine.resume` etc. in tracebacks and direct-target messages, shows the wrapper `pcall` as one frame `pcall`, a failure raised by a protected call's return starts at it.
- `crates/lua/tests/coroutines.rs`: the 123 calls of c01, c02 and c03 against `expected/coroutines.tsv`, each alone in a fresh VM, in the three JIT modes; tracebacks compared by shape.
  `tests/pcall.rs`: `a_failed_resume_returns_three_values` and `engine_functions_work_inside_a_coroutine` changed (the first reads its values through nested `pcall`s because a failed
  resume now spoils the protected call and the host call; the second avoids a native tail call at a coroutine's first frame), `coroutine.create(error)` is refused.
- Spike: `main.rs` (the probe run records `host-abort` and restarts after it), `tests/patch_coroutines.lua.in`, `tests/fuzz_tables.lua.in` (new part `coro`: random mixes of 20 coroutine and
  `pcall` snippets in 1 to 3 `pcall` levels, run with the compiler off for the program's functions and as the VM sees fit; the two outputs must be equal),
  `tests/patch_rules.lua.in` and `patch_depth.lua.in` adapted (a native function called last in a coroutine now ends it).

### Found on the way

- The JIT's trace stitching calls the next function through a continuation frame; the first version of the verdict took that frame for a metamethod handler, so a loop that was hot
  killed its coroutines (`many coroutines 5000`, found by the Rust probe test in the JIT modes, not by the interpreter tests). `lj_cont_stitch` frames are skipped.
- The results of a fast function overwrite its own frame link and function slot, so the VM return of a protected call receives the link in a register.
- `lj_lightud_intern` is needed to build a light userdata on this 64-bit build (`setrawlightudV` alone makes a pointer the decoder cannot read).

### Not done / left

- A spoiled call **inside a library callback** (c02 #18: a coroutine resumed from a `gsub` replacement function): the game spoils the native-to-Lua boundary; here only protected calls
  and the host's call can be spoiled, so the second `pcall` outwards catches the error where the game's first does. Needs the same mark on `FRAME_C` frames and the check in every `lj_vm_call` caller (about ten sites).
- A native-like engine function (`pcall`, `error`) called last by a coroutine's first function does not end it (the wrappers are Lua here; the `resume` wrapper is handled by the rule above).
  Marking the wrappers as natives in `CALLT` needs a chunk-name test in the assembler.
- The traceback text of an error that skipped a spoiled `pcall` stops at it (the handler of the catching call counts frames up to the first `xpcall`).
- Other engine functions written in Lua by the boot shim (`os.time`, `string.split`, ...) are not natives for these rules (`return os.time()` as the last action of a coroutine works here, ends it there).
- `c01_coroutine` #18 and `status nil` texts rely on the wrapper keeping the argument count.
- Costs: see the section "Costs" of `docs/performance/parity-cost.md`; summary below.

### Costs (JIT on, `ljp eval` micro cases, best of 5, ms, load average above 8 because a fuzz campaign ran: noise 10% to 20%; before = the 0034 build, after = 0044)

| case | before | after |
|---|---|---|
| `pcall` of a Lua function 2e6 / of a native function 2e6 (compiled loops) | 1.5 / 0.8 | 1.3 / 0.8 |
| tail call of a Lua function 5e6 / of a native function 3e6 | 2.5 / 194 | 2.6 / 173 |
| resume + yield round trips 5e5 (shallow generator) | 9.1 | 9.5 (+4%) |
| yield from depth 20, 2e5 | 8.6 | 15.7 (+35 ns per yield: the frame walk) |
| create + resume + finish 2e5 | 20.8 | 21.7 (+4%) |
| `table.sort` with a Lua comparator, 1e5 elements | 38.9 | 43.1 (noise) |

The success path of a protected call costs one compare of the global spoil mark at its return (never taken); lua_State grows by 16 bytes (flag and `parent`), the global state by 32.

## Step 6.1i: the math routines and the digits of `%e %f %g` (patches 0045 and 0046)

Role: implementer, lua runtime. Inputs: `spec/lua-vm/math-functions.md` and `number-format.md` with their expected tables, `tests/oracle/lua_vm/numfmt_model.py`, the probe battery; neither the decompiled source nor the shipped Lua was read.
Date: 2026-11-05. Track C for 0045 (third-party permissive source), **Track P for 0046** (the routine is the game's own arithmetic, identified by a spec writer from class E; the implementer worked from the spec and the model only).

**0045, fdlibm math functions.** `lj_fdlibm.c` is fdlibm 5.3 (netlib, Sun's permission notice kept in every section and in THIRD_PARTY_NOTICES.md), joined into one translation unit; word access through functions (no pointer casts, so no strict-aliasing
reliance), constants prefixed per source file, floating-point contraction off, `fabs`/`floor`/`sqrt` from the C library (exact). Why this route and not a host-layer override: the interpreter (`vm_x64.dasc`: `math_extern`, the `^` bytecode), the recorder
and the compile-time folding (`lj_ircall.h`, `lib_math.c`, `lj_vmmath.c`) all call the C library by name, so the routines have to be behind those names; the host layer (the Lua shim) could replace only the interpreter-visible functions and
would cost a Lua call per `math.sin`. The patch renames eleven table entries and five call sites to `lj_fd_*`; nothing else changes. `ldexp`, `fmod`, `floor`, `ceil`, `sqrt` stay (exact operations). Rows equal to the game: see the spec's implementation
status; the 18 last-digit differences are the `StrictMath` column of rule M1. Net against the C library of this machine (48 differing rows, all in `sin atan atan2 sinh cosh log10`): 44 rows fixed and 14 rows made worse (`cos` 4, `tan` 3, `exp` 2, `log` 1, `tanh` 2, `pow` 1, `^` 1), so 18 differ now; a mix (C library for those seven, fdlibm for the rest) would leave only the 4 `log10` rows on this sample but makes the digits depend on the machine and its libm version. Observation: for the rows that exact decimal arithmetic can compute (exp, log, log10, pow) the game equals the correctly rounded result on all of them (QUESTIONS
`lua.vm.math.rounding.001`), so a correctly rounded implementation of those four, in our own code, would beat fdlibm on 8 of the 18 rows.

**0046, ported number format digits.** `lj_numfmt_ported.c` is the model in C: `Round` (ties to even), the wrapped integer power of ten, `RoundSig`, the digit loop by repeated division, and the three styles (fixed, significant, scientific); sign, width,
flags (`-`, `+`, space, `0`, `#`) and non-finite values as in the existing code; entry `lj_numfmt_ported_put`, called first by `lj_strfmt_putfnum` (so the interpreter, the recorder's `IRCALL_lj_strfmt_putfnum` and the compile-time fold use it); the game-style
`tostring` path (`STRFMT_G14`) is untouched. All loops are bounded, output is built in a local buffer of fixed size, the error of rule F4 is raised before anything is written. Agreement and the model difference (negative digit): see the ledger row.
The case that never returns (F9) falls back to the existing exact path.

Evidence (variant `m46`, 2026-11-05): probe battery 741 of 751 before (variant y4) and 746 of 751 after, lenient and strict, identical with the JIT on, `hotloop=1` and off (0045 alone: 741; the five new agreements are the `%.17g`-family probes);
`run_tests.sh m46`: model check digest 734316933, constructor order, jit sanity (results identical in the three modes), number text 199,955 cases, all `patch_*.lua.in` suites including the new `patch_math_numfmt.lua.in`, shipped-Lua load check, all unchanged;
`cargo test -p pz-lua` 77 tests before, 87 after (with and without the `jit` feature; release profile too); differential test of the port against the Python model on 36,000 random conversions (%f, %g, %e with precisions 0 to 17, values from 1e-12 to 1e25 and integers up to 1e18): 35 differ, all of them a negative
digit that the model prints and the port rejects as an error (rule F4).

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
    python3 spikes/luajit-patches/annotate/regen.py --require-all   # rebuild the series with its headers and `pzr:` marks (convention: crates/lua/luajit-patches/README.md)
    spikes/luajit-patches/annotate/compare_objects.sh <tree> <tree>  # proof that the marks change no generated table or object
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
