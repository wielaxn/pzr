# Audio call-trace shim

A small C shared library of our own that is preloaded (`LD_PRELOAD`) into the **stock** client's JVM. It records every call the game makes to FMOD as
`pzr-audio-trace/1` lines ([format](../../../docs/dev/tool-formats.md), section 6) and forces FMOD's no-sound output, so the stock client cannot reach a
sound device. Task A4 of [audio](../../../docs/design/audio.md). Nothing of the install is copied or committed: the stub list is generated at build time from
the names the install's FMOD bridge imports (`nm -D`), and the shim finds the real library functions at run time.

```
python3 tools/audio/trace_shim/build.py             # .local/audio/trace_shim/libpzr_audio_trace.so (gcc or clang; the install from .local/config.toml)
python3 tools/audio/trace_stock.py --scenario ui_menu_click --runs 3     # the usual entry: stock runs through ui_oracle.py, silent, behind the lock
python3 tools/audio/trace_summary.py .local/golden/audio/<run>/trace.jsonl
python3 -m unittest tests/test_audio_trace.py       # includes a short FMOD session under the shim (needs the install and a C compiler)
```

## How it works

- The game's Java reaches FMOD through its own bridge library, which imports the public C names of the core library and the C++ method names of
  Studio. A preloaded library comes first in the symbol search, so the bridge binds to the shim's functions. `gen_stubs.py` writes one tiny stub per imported
  name; each loads its table index and jumps to `common.S`, which saves the argument registers and stack words, lets `trace_shim.c` log and look up the real
  function (`dl_iterate_phdr` + `dlopen(RTLD_NOLOAD)` + `dlsym`), calls it with the same arguments and returns its result. Any signature works; `api.tsv`
  only says how to print the arguments (typed) or leaves them raw.
- Silence: before Studio initialises (and on a direct core initialise) the output type is replaced by no-sound, and an `info` line records what the client asked for.
- Switches: `PZR_AUDIO_TRACE_FILE` (without it the shim only forces the output), `PZR_AUDIO_TRACE_QUERIES=0` (leave out the getters).

## Limits

Calls inside the FMOD libraries, FMOD's callbacks into Java (only their registration is seen), the time FMOD spends, and every sound path that does not go
through FMOD are not in the trace. The shim must be rebuilt with `build.py` when `api.tsv` or a C source changes (`trace_stock.py` does it when the library is
older than its sources).
