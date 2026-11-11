# Harness audio_trace

The FMOD call sequence of the stock client against ours, per named scenario ([audio](../../../docs/design/audio.md), sections 6 and 9; format in
[tool-formats](../../../docs/dev/tool-formats.md), section 6). It closes ledger rows of the audio categories as their specs are written (A5); today it
holds the interface scenario `ui_menu_click` for the stock side.

```
stock:   python3 tools/audio/trace_stock.py --scenario ui_menu_click --runs 3     # stock client, silent, behind .local/client.lock; about 100 s a run
summary: python3 tools/audio/trace_summary.py .local/golden/audio/ui_menu_click-<run>/trace.jsonl
compare: python3 tools/parity/audio_trace/compare.py [--engine FILE]
check:   python3 tools/parity/audio_trace/compare.py --self-test
runner:  python3 tools/parity.py run audio_trace
```

## Scenarios

`scenario.toml` lists them: the Lua script the stock client runs (through `tools/oracle/ui_oracle.py` and the mod `pzr_ui`), the marks it must write, and
where our trace is written. `ui_menu_click` (`tests/oracle/audio/scenarios/ui_menu_click.lua`): the main menu idle, the pointer in an empty place, a hover over
two buttons, off them, a hover over and a click on OPTIONS, a hover over and a click on the AUDIO tab, a hover over and a click on BACK, ESC at the main menu.

## Checks

The golden is the set of valid stock runs under `.local/golden/audio/` (not committed). Every run passes the validity checks of the design (output no-sound
and no audio stream, library 2.03.09 and the bank loads, the marks, the update rate, no unexpected FMOD error). The stock runs must agree on the commands of
each phase (their own noise is the tolerance: where they differ the rule is not exact). Ours is compared per phase on (function, name) and on the delay in
audio frames from the start of the phase to each event start, which must lie within the stock range widened by the stock spread (at least one frame). With
N = 3 the spread is a thin estimate: take more stock runs before trusting a tight window.

## Ours

BLOCKED (exit 3) until the audio driver of task A9 writes `.local/engine/audio_trace_ui_menu_click.jsonl` from the `Recording` backend in the same format,
with the same marks. The harness has no engine probe yet.
