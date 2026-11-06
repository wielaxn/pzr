# Lua-Java bridge probes (roadmap step 6.6)

Spec writer probes for `spec/lua-bridge/lua-java-bridge.md`. Each file runs inside the stock dedicated server through
the `explore` scenario (`tools/oracle/run.py --scenario explore --map-setup --probe-lua FILE`). The shared header
`probes/prelude.lua` defines `T(label, fn)`, which runs `fn` under `pcall` and prints `label => ok|ERR n=<count> values`.

    tests/oracle/bridge/make_probe.sh b01_basics        # writes .local/bridge/b01_basics.txt
    DEBUG=1 tests/oracle/bridge/make_probe.sh b09_events_reflect   # server with -Ddebug=true
    PORT=17301 tests/oracle/bridge/make_probe.sh b14_pcall           # another UDP port (default 17261; the port and the next one are used)

| Probe | Covers |
|---|---|
| b01_basics | ArrayList calls, conversions, nil, errors, operators on Java values |
| b02_meta | `__classmetatables`, method tables, `.class` |
| b03_hooks, b03a | method replacement, subclass tables, metamethods, items |
| b04_static | Math, Integer, Long, Float, Double, Boolean: static calls, saturation, constants |
| b05_poison | the argument bookkeeping bug (Q071) |
| b06_collections | lists, maps, sets, iterators, arrays |
| b07_enums_ctor | enums, constants, constructors, `instanceof`, globals |
| b08_misc | static field kinds, Lua values into Java, callbacks, method calls on numbers and nil |
| b09_events_reflect | events, reflection helpers (plain and debug) |
| b10_overload_numeric | numeric overload widths |
| b11_counts | argument counts, varargs, swallowed values |
| b12_arrays | Lua tables as Java arrays |
| b13_vector | the Vector and Stack entries |
| b14_pcall | what `pcall` returns for 51 kinds of failure (rule E9) |
| b15_coroutine | errors inside coroutines (ends the scenario badly: the run is discarded, read its snapshots) |
| b16_game_overloads | which numeric-width overload runs for the game's own classes (O6a); run it 8 times and compare |
| b17_overload_errors | the message of 72 failing calls on single and overloaded names (O4) |
| b18_missing_callback, b19_callback_kinds | the break callback named by an item script: missing, erroring, non-function (boot spec B8) |
| b20_ctor_args | second signature crawl: constructs classes with argument sets (debug mode); run through `make_ctor_probe.sh FIRST COUNT` (candidate list `.local/bridge/ctor_candidates.txt` is made from the `api_dump` and `api_signatures` goldens) |

Caveat that shaped the probes: a failed overloaded call followed by a failed single-signature call poisons the next calls
(Q071), so failing calls are placed last in a file, `T` retries its output, and a run is read for lines that repeat an
earlier message. Outputs are copied to `.local/golden/bridge/` (not committed).
