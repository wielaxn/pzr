# Coroutines: what works, what breaks, and what the game does when it breaks

Ledger ids: lua.vm.coroutine.basic.001, lua.vm.coroutine.yield.001, lua.vm.coroutine.error.001, lua.vm.coroutine.tailcall.001          Tier: exact for the working cases; the breaking cases are recorded outcomes
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/lua-vm/coroutines.md"

## Behaviour

Coroutines work for the plain uses mods make (generators, `wrap` iterators, yield and resume with values, nesting, yield inside a Lua-implemented library function such as
`table.sort`). They break in specific, reproducible ways: an `error()` raised inside a coroutine, a native function called as the last action of a coroutine function, and a yield from
inside a native callback leave the VM in a corrupted state. This spec records each outcome, including what the server does afterwards. The 6.1d note "the game's behaviour here is a
defect; do not copy" is replaced by exact records: a mod can depend on the working cases, and the breaking cases are observable, so a faithful VM needs the rule or a documented decision not to copy it.

## Inputs

Coroutine library calls: `create`, `resume`, `yield`, `wrap`, `status`, `running`.

## Outputs

Values, Lua errors with fixed texts, and, in the breaking cases, errors that skip an enclosing `pcall` or stop the calling script.

## Rules

Measured by probes `c01_coroutine` (60 calls), `c02_coerror` (32 calls) and `c03_yield_meta` (31 calls) of tests/oracle/lua_vm/probes. Breaking calls were run again alone in their own server run
(`isolate.sh`, 15 runs) to separate causes. Records: [expected/coroutines.tsv](expected/coroutines.tsv).

### Working behaviour

- Y1. `coroutine` has the members `create`, `resume`, `running`, `status`, `wrap`, `yield` (and `__index`, an engine addition). No `isyieldable`.
- Y2. `coroutine.create(f)` returns a value of type `coroutine`; `status` of a fresh one and one that has yielded is `suspended`; after the body returns it is `dead`; a coroutine that resumed another is `normal` while that runs
  (seen from the resumer's side: 1 case).
- Y3. `resume(c, ...)` returns `true` followed by the values yielded or returned (any number, nil values kept: `yield(nil, nil)` gives `true, nil, nil`; `return` with 5 values gives 6 results; a body that returns nothing gives only `true`). The extra
  arguments of the first resume are the body's parameters; the extra arguments of a later resume are the values `yield` returns. `coroutine.running()` returns one value: the coroutine inside a coroutine, nil in the main script (no second "is main" value).
- Y4. Errors raised **by resume itself** are real Lua errors (they raise; `resume` does not return `false`), each with a fixed text (the `pcall` text is the message plus ` java.lang.RuntimeException`): resume of a dead coroutine
  `Can not resume coroutine that is in status: dead`; of a non-coroutine `argument must be a coroutine`; with no argument `missing argument #1 to 'resume'`; `status` the same two texts with `'status'`; `create` of a non-function, a
  native function (`print`) or nothing `argument must be a lua function` / `missing argument #1 to 'create'`; `wrap(5)` the create text. Resuming a coroutine from itself or from the one it resumed: see Y12.
- Y5. `wrap(f)` returns a function that resumes; arguments and results pass as for `resume` without the leading `true`; calling it after the body finished raises `Can not resume coroutine that is in status: dead`
  (pcall gives `false, <that text> java.lang.RuntimeException`); a `wrap` function works as a generic-`for` iterator (`1,2,3,4` from a generator with four yields).
- Y6. `yield` outside any coroutine raises `Can not yield outside of a coroutine`.
- Y7. Yield from inside a function called with `pcall` (inside a coroutine) does **not** suspend the coroutine: the yield raises `Can not yield outside of a coroutine` inside the protected call, `pcall` returns `false, <text>`, and the
  coroutine goes on to run to its end. A script that expects `pcall(f)` to suspend with `f` yielding sees the coroutine finish (`resume` returns `true, "done"` and the status is `dead`), 3 cases. Yield through `xpcall` is not testable
  (`xpcall` does not exist).
- Y8. Yield works through Lua-implemented library functions: from a `table.sort` comparator (resume returns the yielded value, status `suspended`) and from a chunk compiled by `loadstring` and called inside the coroutine (resume returns the value, then finishes); more cases in Y14.
- Y9. Nesting works: a coroutine that resumes another which yields (outer sees the inner value, outer finishes), depth 100 of coroutines each resuming the next, 5,000 coroutines created and resumed in a row, upvalues and globals are shared normally.

### Breaking behaviour

The server survives all of these (it keeps running and quits on the console command), and later coroutine work in the same script is normal (a new coroutine resumes and yields correctly after a catch). The server log gets `ERROR`
lines naming the original error and the text `Internal Kahlua error - coroutine changed in pcall` (observed text), then a stack dump.

- Y10. **`error()` inside a coroutine body.** `resume` does not return `false, message`. The error escapes one level of `pcall` more than it should: the nearest enclosing `pcall` is skipped and the next one out catches it with the value
  `error - call stack depth changed.` (plus ` java.lang.RuntimeException`), not the original message; when there is no second `pcall`, the error stops the calling script (the explore host records the script as failed and the server goes on).
  Measured with the resume of a failing coroutine below 1 to 4 explicit `pcall` levels: with the probe's own `pcall` as level 1 the script stopped (1 case); with 2 levels the outer one caught it (1); 3 levels: the second-nearest caught (1);
  4 levels: the second-nearest caught (1). The same holds for `error` with level 0, a table value, a nil value (the text differs for these only in the NPE variant, Y11) and for a coroutine that yielded first and errors on its next resume.
  The coroutine is `dead` afterwards and resuming it raises the dead text. Through `wrap` the same happens with the text `Internal Kahlua error - coroutine changed in pcall`, delivered to the second-nearest `pcall` (3 cases). A resume made in a
  `string.gsub` callback behaves the same (the catching `pcall` is the second nearest).
- Y11. **A native function called as the last (tail) action of a coroutine function.** A coroutine body, or any Lua function called from it, that ends with `return select("#", ...)`, `return tostring(x)`, `return math.floor(x)`, `return unpack(t)`,
  `return coroutine.status(c)` or `return coroutine.running()` makes `resume` raise `Cannot read field "prototype" because "closure" is null` (a null-pointer exception text), caught by the nearest `pcall` normally (9 cases, also after a yield). The same calls
  not in tail position (`local n = select(...) return n`) work, and so do tail calls of Lua functions (`return g()` gives 42). A tail call of `coroutine.yield` (`return coroutine.yield(7)`) ends the coroutine at once: `resume` returns `true, 7` and the status is already `dead` (the yield acts as a return). A body that is itself a native function
  (`coroutine.create(print)`) is refused at create (Y4). When the `resume` call itself is the tail call of a function whose coroutine fails (`return coroutine.resume(c)` with an `error()` body) the failure is this null-pointer text instead of Y10's text and also
  escapes the script.
- Y12. **Resuming a running or normal coroutine** (`resume` of itself, or of the coroutine that resumed this one) raises `Can not resume coroutine that is in status: normal` internally and the visible effect is Y10 (the script stops when no second `pcall` exists).
- Y13. **A runtime error detected by the VM** inside a coroutine (indexing nil) is the one error that `resume` returns properly: `false, attempted index: y of non-table: null` and the status becomes `dead` (2 cases; a native call before it makes no difference).
- Y14. **Yield from inside a function that the VM or a native library function calls on the script's behalf** (probe `c03_yield_meta`, 31 cases, each case run to its first and second resume):
  works (resume returns the yielded value with status `suspended`, the next resume continues): `__call` handlers, `table.sort` comparators (and again on the next comparison), chunks from `loadstring` (also after `setfenv`), the argument of a native function
  (`select("#", yield())`, `tostring(yield())`, `string.format("%s", yield())`), a table constructor with two yields, a `while` condition function that yields at each pass, 50 and 150 nested Lua calls, a `wrap` generator used inside a coroutine.
  Does **not** work, same consequence as Y10 (the error `Can not yield outside of a coroutine` is raised and unwinds past the nearest `pcall`; with no second `pcall` the calling script stops): `__index`, `__newindex`, `__add`, `__unm`, `__concat`,
  `__eq`, `__lt` and `__le` handlers (8 cases) and a generic-`for` iterator function (1 case).
  Does not work, **silently**: yield inside a `string.gsub` replacement function and inside a `__tostring` handler (called by `tostring` or inside a concatenation) never returns; the script that called `resume` simply stops (no error value; the server keeps ticking: its
  frame counter ran on to 472 frames while the host script never finished) and the log shows the Y10 lines (3 cases).
  Not applicable (no handler runs): `__len` is not used by `#`, the `__index` of a table given to `gsub` or to `pairs` is not called, `xpcall` and `table.foreach` do not exist.

## Quirks

Y10 (error skips a `pcall`), Y11 (native tail call fails), Y14 (callback yield stops the script) are all defects of the original, kept as observed outcomes. Registry rows `Q107` to `Q109`. Our VM may implement them as exact copies (to be
bug-compatible) or fix them behind one switch; mods written for the original could depend on Y7 (pcall plus yield never suspends) and Y13, the shipped Lua has no `coroutine.` use and the Workshop mods on the oracle machine have 4 (counted in step 6.1d).

## Ranges and edge cases

Not observable: the exact catching rule of Y10 when `pcall` is called through Java (no case) and which `pcall` catches when the failing coroutine was resumed from inside a coroutine (not run).

## Randomness

None.

## Lua-visible API

`coroutine.create/resume/running/status/wrap/yield`.

## Harness

`python3 tests/oracle/lua_vm/run.py c01_coroutine --auto --timeout 60`, `... c02_coerror --auto`, `... c03_yield_meta --auto`, `tests/oracle/lua_vm/isolate.sh c01_coroutine risky 9 16 26 ...`.
