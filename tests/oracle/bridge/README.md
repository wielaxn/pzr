# Lua-Java bridge probes (roadmap step 6.6)

Spec writer probes for `spec/lua-bridge/lua-java-bridge.md`. Each file runs inside the stock dedicated server through
the `explore` scenario (`tools/oracle/run.py --scenario explore --map-setup --probe-lua FILE`). The shared header
`probes/prelude.lua` defines `T(label, fn)`, which runs `fn` under `pcall` and prints `label => ok|ERR n=<count> values`.

    tests/oracle/bridge/make_probe.sh b01_basics        # writes .local/bridge/b01_basics.txt
    DEBUG=1 tests/oracle/bridge/make_probe.sh b09_events_reflect   # server with -Ddebug=true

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

Caveat that shaped the probes: a failed overloaded call followed by a failed single-signature call poisons the next calls
(Q071), so failing calls are placed last in a file, `T` retries its output, and a run is read for lines that repeat an
earlier message. Outputs are copied to `.local/golden/bridge/` (not committed).
