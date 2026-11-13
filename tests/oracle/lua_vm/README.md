# Lua VM spec probes (roadmap step 6.1e)

Spec-writer probes for `spec/lua-vm/*.md`. Each probe file runs inside the stock dedicated server through the `explore` scenario of
`tools/oracle/run.py` (scratch cache directory, private port 17771, `quit` stop, one server at a time). `probes/prelude.lua` is put in
front of every probe: `out(line)` writes one result line, `T(label, fn, ...)` runs `fn` under `pcall` and prints `#n label => ok|ERR n=count values`
(strings as character codes), and `BEGIN n label` before it so a call that takes the host script down is found.

    python3 tests/oracle/lua_vm/run.py NAME [--auto] [--tz ZONE --tag TAG] [--extra-mod DIR] [--keep] [--only N] [--timeout S]
    python3 tests/oracle/lua_vm/decode.py .local/lua_vm/NAME.txt      # codes back to text
    tests/oracle/lua_vm/isolate.sh NAME TAG N1 N2 ...                  # each numbered call in its own server run
    python3 tests/oracle/lua_vm/mathcmp.py .local/lua_vm/m01_math.txt  # math results against the JRE's Math, StrictMath and libm
    python3 tests/oracle/lua_vm/numfmt_model.py .local/lua_vm/m01_math.txt   # model of %f/%g against the game's strings
    tests/oracle/lua_vm/mkmod.py                                      # builds the scratch mod .local/lua_vm/zzr_uni for u02, u07

Outputs go to `.local/lua_vm/` (not committed). `java/Ref.java` computes reference values with the JRE inside the oracle install (compile with any
`javac --release 17 -d .local/lua_vm/java tests/oracle/lua_vm/java/Ref.java`, run with `.local/oracle-install/jre64/bin/java -cp .local/lua_vm/java Ref MODE`).

Safety (owner alarm 2026-11-05): a recursion probe that overflows many times writes one stack trace per overflow into `server.log`; one run reached 42 GB and the
runner read it whole (19.5 GB resident). Now: the wrapper waits for 12 GB of available memory, caps the runner process at 2 GB (`PZR_RUNNER_AS_LIMIT_MB`), the runner stops
the server when `server.log` passes 256 MB (`log-cap`) and reads only the first and last 4 MB of a log. Depth probes use a fixed small number of overflow events
(`d03_depth_bounded`), never an exponential search (`d01_depth` is kept only for its mode list). Do not run `d01_depth`.

| Probe | Spec |
|---|---|
| u01 to u09 | unicode-strings |
| m01_math, n01_format | math-functions, number-format, os-time-date |
| c01 to c03 | coroutines |
| d02, d03 | call-depth |
| k01, k02 | table-keys |
| o01_time | os-time-date |
| e01_errors, x01_limits | error-texts, limits |
| z01_batch | d03 + d02 + n01 in one run |
| dbg01_options, dbg02_reload, dbg03_reflect, dbg04_scripts | ui/debug-mode (run normal and with `--jopt=-Ddebug=true`; dbg02 needs `--extra-mod .local/lua_vm/zzr_dbg`, dbg04 `--extra-mod .local/lua_vm/zzr_dbgscript`) |
