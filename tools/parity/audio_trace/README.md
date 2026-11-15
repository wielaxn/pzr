# Harness audio_trace

The FMOD call sequence of the stock client against ours, per named scenario ([audio](../../../docs/design/audio.md), sections 6 and 9; format in
[tool-formats](../../../docs/dev/tool-formats.md), section 6). It closes the ledger rows `audio.ui.*` of the interface slice of the audio pass
([ui spec](../../../spec/audio/ui.md)) and the rows of the other categories as their specs are written (A5).

```
stock:   python3 tools/audio/trace_stock.py --scenario ui_menu_click --runs 3     # stock client, silent, behind .local/client.lock; about 100 s a run
ours:    python3 tools/parity/audio_trace/run_ours.py --scenario ui_menu_click    # the real FMOD, no-sound output at real-time pace, no window; about 40 s
summary: python3 tools/audio/trace_summary.py .local/golden/audio/ui_menu_click-<run>/trace.jsonl
compare: python3 tools/parity/audio_trace/compare.py --scenario ui_menu_click [--engine FILE]
check:   python3 tools/parity/audio_trace/compare.py --self-test
runner:  python3 tools/parity.py run audio_trace
```

## Scenarios

`scenario.toml` lists them: the Lua script the stock client runs (through `tools/oracle/ui_oracle.py` and the mod `pzr_ui`), the marks it must write, and
where our trace is written. Menu scenarios run on ours too; a world scenario is blocked (exit 3) until a world starts.

| Scenario | Context | Drives |
|---|---|---|
| `ui_menu_click` | menu | the main menu idle, the pointer in an empty place, a hover over two buttons, off them, a hover over and a click on OPTIONS, on the AUDIO tab and on BACK, ESC at the main menu |
| `ui_menu_screens` | menu | the credits with its buttons, every options tab, a tick box, a combo list, the sliders, APPLY, ACCEPT, BACK with and without changes, a text box, Play |
| `ui_world_hud` | world | the loading screen and its click, the HUD buttons, inventory, context menu, windows, dialog, speed buttons, ESC pause and resume, the map |
| `title_lightning` | menu | the title screen for the length of the first lightning marker |

The scripts are `tests/oracle/audio/scenarios/*.lua`. Probes beside them: `tests/oracle/audio/video_audio_probe.py` (the video's sound),
`fmod_music_markers.py` (the marker times of the music event), `fmod_event_lengths.py` (the sub-sound lengths of the interface events).

## Checks

The golden is the set of valid stock runs under `.local/golden/audio/` (not committed). Every run passes the validity checks of the design (output no-sound
and no audio stream, library 2.03.09 and the bank loads, the marks, the update rate, no unexpected FMOD error, no error of the game's own Lua). The stock
runs must agree on the commands of each phase (their own noise is the tolerance: where they differ the rule is not exact).

Ours is compared per phase (the commands before the first mark are the phase `boot`, compared in order) on the commands (function, name and the
arguments that carry the behaviour; the order inside one audio frame is free; the pause through the channel call and the pause through the group call
are one command; the arguments of `Set3DAttributes` are not compared), on the life of every instance that ran to its end in milliseconds against the
sub-sound window of its event (spec/audio/ui.md UA34: shortest sample minus 5 ms to longest plus 100 ms), and on the start delay in audio frames from
the phase's start mark: not later than the stock's range widened by its spread (at least one frame); earlier is allowed, because the stock's delay
includes the runner's input latency (UA33). The start-up commands whose arguments the trace does not show are left out (`UNCOMPARED` in `compare.py`,
`spec/QUESTIONS.md` `audio.ui.boot.001`, deviation D230). The stock loads each bank from its file and ours maps the file and loads it in place (`LoadBankMemory`, D380, to keep the samples out of the heap): the two names are one command in the comparison (`ALIASES`), the bank is named by its path in both.

## Ours

`run_ours.py` runs the scenario's script on the client role of the Lua host (`pz-lua-api` example `ui_input_probe --audio --realtime`): the shipped
Lua plays through the audio backend, the real FMOD with `PZR_AUDIO=nosound-realtime` (no device is opened; the probe refuses any other mode), and the
trace writer of `pz-audio` writes `pzr-audio-trace/1` to the scenario's `engine_output` (`PZR_AUDIO_TRACE_FILE`). The scenario's `mark` rows go into
the trace in order with the calls (`PZR_MARK`). No window is opened and the client lock is not needed.
