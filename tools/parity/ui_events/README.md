# Harness ui_events

Interface step U5: the client events, headless. Specs: `spec/ui/events.md` (E1 to E9, E14), `spec/ui/boot-and-flow.md` (B6, B20, B22). Plan: `docs/plans/agent-queue.md`, "User interface".

```
python3 tools/parity.py run ui_events
cargo run -p pz-lua-api --release --example ui_options_probe -- --scripts C_menu_event_names.lua,C_event_dispatch.lua,C_event_error_listener.lua,C_event_trigger_overload.lua,C_menu_frame_events.lua,C_menu_frame_rate.lua --out /tmp/ui_events
python3 tools/parity/ui_events/compare.py --engine /tmp/ui_events
python3 tools/parity/ui_events/compare.py --self-test
```

## Engine side

`ui_options_probe` (shared with `ui_options`) boots the client role to the main menu and runs the oracle's event probes on it with the runner `tests/oracle/ui/engine_runner.lua`: the
names of `Events` at the menu, the dispatch rules (order, non-function adds, a listener added or removed while the event runs, the argument kinds, the numbers of arguments of
the two trigger functions), the error rule, the menu frame events and the frame rate (the frames are a fixed step, so the 5,000 ms wait is 300 frames).

## Oracle side

The recorded stock runs under `.local/ui`: `s1-probes-*` and the later probe runs. The compare runs `tests/oracle/ui/check_C.py` on both and compares the verdict of each rule of `RULES`,
then the rows of the probes that count no frames, tag by tag (the lists of event names as sets, without the events the probes of the stock's run made before).
