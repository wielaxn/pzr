# Call depth: where the game raises "Stack overflow"

Ledger ids: lua.vm.depth.plain.001, lua.vm.depth.native.001          Tier: exact for the frame-counted modes; statistical for the modes that recurse through Java
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/lua-vm/call-depth.md"

## Behaviour

Nested Lua calls are limited by a call-frame budget. When it is exceeded the call raises the Lua error `Stack overflow` (the `pcall` text is `Stack overflow java.lang.RuntimeException`), which a script can catch; the server does not
abort and a Java stack overflow is converted to the same error. Tail calls do not count (an unbounded tail-call chain, 1,310,720 deep, ran). The limit depends on what the recursion goes through.

## Inputs

A recursive function and a depth `n` (the argument that reaches the base case: `f(n)` makes `n + 1` nested activations of `f`).

## Outputs

`f(n)` returns normally, or `pcall(f, n)` returns `false, "Stack overflow java.lang.RuntimeException"`.

## Rules

Measured by probe `d01_depth` (first measurement, exponential search then bisection, one run; it logged one stack trace per overflow and is retired), and by `d03_depth_bounded`, `d02_depth2` and `z02_depth3` (fixed small number of overflow events per mode, see the harness README; run inside `z01_batch` and alone). The last of these ran into the 256 MB log cap while bisecting the `__tostring`, `gsub`, `sort` and `__add` modes (their nested Java exception messages grow with the depth), so those four modes are measured by `d01_depth` and `d03_depth_bounded` only. `max_ok` is the largest `n` that
completed in the pcall of the probe (which sits 2 Lua frames and 1 native frame above the first `f`). The edge held in 3 rechecks per mode unless noted.

| way of nesting | max_ok | min_fail | frames per level |
|---|---|---|---|
| plain recursion `1 + f(n - 1)` | 992 | 993 | 1 |
| plain recursion with a local `local r = f(n-1); return r + 1` | 992 | 993 | 1 |
| through `pcall(f, n - 1)` | 496 | 497 | 2 (the native `pcall` counts) |
| through `__call` | 992 | 993 | 1 |
| through `__index` function | 590 | 591 | not a whole number: limited by the Java stack, see D3 |
| through `__add` | 590 | 591 | edge unstable (one recheck of 590 failed) |
| through `__tostring` via `tostring` | 495 | 496 | 2 |
| through a `string.gsub` replacement function | 330 | 331 | 3 |
| through a `table.sort` comparator | 118 | 119 | about 8 (sort is Lua code of the game's stdlib) |
| tail calls `return f(n - 1, acc + 1)` | no failure up to 1,310,720 | | 0 |

- D1. **Two budgets apply to nested calls.** (a) Call frames: about 1,000 in one thread, a native function (`pcall`, `tostring`, `gsub`) counting as one frame like a Lua function, tail calls reusing the frame. (b) Value-stack slots: about 2,900 (the largest
  `unpack(t, 1, n)` that works is n = 2,957, see [limits](limits.md) L5); every Lua activation uses as many slots as its function has registers (parameters, locals and temporaries). A plain recursive function uses about 3 slots, so both budgets are reached at the same depth
  (991 levels); a function with more locals reaches the slot budget first (probe `z02_depth3`, first part, bisected from 1 to 1100):

  | extra locals in the function | 0 | 6 | 14 | 30 | 60 |
  |---|---|---|---|---|---|
  | deepest `n` that works | 991 | 368 | 183 | 91 | 46 |

  (depth x (extra locals + about 2) is 2,850 to 2,910 for the four rows with extra locals; the 8-parameter function and the 10-local function of `d02_depth2` both failed below 701.) A recursion through `loadstring(...)(...)` (two activations and a native frame per level) reaches 423.
- D2. **Base shift.** The limit moves one for one with the depth already used: starting the same recursion from inside 0, 1, 5 and 100 nested plain calls gives 991, 990, 986 and 891 (probe `d02_depth2`). The value is the same in three repeats (991, 991, 991), after 3,000
  warm-up calls (991, the JIT of the original makes no difference) and for a recursion written with a closure (991). With the probe's host frames (the explore host's `pcall` and the probe chunk, 2 frames) the total is 1,000 frames: from the top of a script that the game starts with a
  deeper stack (an event handler) fewer levels are left. Error value after an overflow: `Stack overflow java.lang.RuntimeException`; `pcall(plain, 10)` works afterwards (3 checks).
- D3. Recursion through a metamethod or a library callback is limited partly by the Java thread stack, so the edge varies a little: `__index` handler 586 and 590 on two fresh closures in one run (590 or 591 in two other runs), `__add` handler 590 in one run and failing at 590 in three
  repeats in another, `__tostring` via `tostring` 495 (one run where 494 failed and 495 passed, three repeats of 495 passing), `string.gsub` callback 330 (331 passed from a shallower base), `table.sort` comparator 118 (119 failed, 3 repeats of 118 passed), `__call` handler 992, a
  call through `pcall` 496 (2 frames per level, 3 repeats). A faithful VM can only reproduce the typical value; do not test the edge of these modes exactly (a test may use a margin of 5).
- D4. The error value is the text `Stack overflow` plus ` java.lang.RuntimeException` (through `gsub` callbacks the Java wrapper text repeats once per level: `java.lang.RuntimeException: java.lang.RuntimeException: ... Stack overflow`,
  330 deep at the edge), the traceback is the stack of frames. A Java `StackOverflowError` was never seen: every overflow was converted.
- D5. After the error the script continues normally: `pcall(plain, 10)` works after an overflow.
- D6. **The server log gets one stack trace per overflow.** Each overflow writes about 1,000 stack frames into `server.log`; a probe with hundreds of overflows or a recursion that fails at every level (coroutine resume chains, `gsub`
  callbacks) can write gigabytes (one run reached 42 GB before it was stopped). This is original behaviour and part of the rule.

## Quirks

The limit counts frames of the original VM; a LuaJIT-based VM with a different frame model reaches `Stack overflow` at other depths. Matching the numbers needs a frame counter, not the C stack (patch `LJ_STACK_MAX` or a counter in the call path).
Registry row `Q110`.

## Ranges and edge cases

Not measured: recursion depth inside a coroutine (a separate run is needed: the failing resume chain of `d01_depth` is what produced the 42 GB log, so a coroutine depth probe must run with the log cap), loadstring recursion (the mode of `d03_depth_bounded`
is recorded in the expected file).

## Randomness

None.

## Lua-visible API

None (an error text).

## Harness

`python3 tests/oracle/lua_vm/run.py z01_batch` (contains `d03_depth_bounded`, `d02_depth2` and `n01_format`), `... z02_depth3` (stopped by the log cap after 7 results; only run it with the cap). Do not run `d01_depth`.
