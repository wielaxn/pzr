# Compile, size and nesting limits of the Lua VM

Ledger ids: lua.vm.limits.compile.001, lua.vm.limits.runtime.001          Tier: exact
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/lua-vm/limits.md"

## Behaviour

The compiler and the library have fixed limits. Most are the limits of stock Lua 5.1 (200 syntax levels, 200 locals, 60 upvalues); a few differ (no limit on constants or table items in the sizes tried, 32 captures, 247 call arguments), and the
deep-pattern case ends in a Java out-of-memory error.

## Inputs

Generated Lua source and library calls of growing size.

## Outputs

`loadstring` returns `nil, text`, or the call raises; texts below.

## Rules

Measured by probe `x01_limits` (tests/oracle/lua_vm/probes/x01_limits.lua; exponential search then bisection, sizes capped for safety). Results: [expected/limits.tsv](expected/limits.tsv). Limits of recursion depth: [call-depth](call-depth.md).

- L1. Syntax nesting: the limit is reached at 200 levels (`chunk has too many syntax levels`): parentheses `((((1))))` 198 deep compile, 199 do not; table constructors `{{{}}}` 199 compile, 200 do not; `do` blocks 199; `if ... then` 199; `while` loops 199; a chain of
  unary minus, of `not`, of right-associative `..` and of `^` 198; nested function definitions 99 (each counts two levels). Left-associative chains have no limit up to 100,000: `1 + 1 + ... + 1`, `a and a and ...`, `f()()()...`, `a.b.c.d...`.
  The error text is `[string "<start of the source>..."]:1: chunk has too many syntax levels`.
- L2. Locals: 200 locals in one function compile, 201 do not: `main function has more than 200 local variables` (line 201) or, for parameters, `function at line 1 has more than 200 local variables`. Upvalues: 60 compile, 61 do not (`function at line 63 has more than 60 upvalues`, see [error-texts](error-texts.md)).
- L3. Call arguments: 247 arguments in one call compile, 248 do not (`function or expression too complex near `<eof>``).
- L4. No limit found up to the tried sizes for: items in a table constructor (1,000,000), different string constants in one function (1,000,000), statements in a chunk (1,000,000), source length (2,000,000 characters), a string literal (2,000,000), `string.rep` result
  (4,000,000 units), `table.concat` of 1,000,000 items, a table filled with 2,000,000 array items, `string.format("%100000s")` (width 100,000), `%b()` nesting 1,000,000 deep.
- L5. `unpack(t, 1, n)` with a growing `n`: about 2,957 values (2,958 failed in the first attempt; the edge is flaky, a value-stack limit); the same stack limit applies to the arguments of a call.
- L6. Captures in a pattern: 32 are allowed; 33 give `java.lang.RuntimeException: too many captures in find java.lang.RuntimeException`. (The earlier error matrix showed that 40 captures in one `find` return nil: this probe's sizes are the exact bound, 32.)
- L7. `(a?)*n` followed by `a*n` patterns up to n = 20 finish.
- L8. A pattern with a lazy match over a long subject: `string.find(string.rep("a", n), ".-b")` works for n = 4,000 and **fails at n = 4,001 with `Java heap space java.lang.OutOfMemoryError`** (an error value `pcall` can catch). After this case the probe's server exited by itself (`stop=already-exited`), so the out-of-memory error
  can end the whole server; the rest of the list (`string.rep("", n)`) was not measured.
- L9. The out-of-memory limit is the JVM heap of the pinned server start script, not a Lua rule; the engine need not reproduce the number, only that a long lazy match is allowed to the size a mod can use. Not observable: the exact byte budget.

## Quirks

L5 and L8 depend on the Java stack and heap. Registry row `Q111` (pattern matching recursion depth).

## Ranges and edge cases

See the rules.

## Randomness

None.

## Lua-visible API

`loadstring`, `string.*`, `unpack`.

## Harness

`python3 tests/oracle/lua_vm/run.py x01_limits --auto --timeout 120`.
