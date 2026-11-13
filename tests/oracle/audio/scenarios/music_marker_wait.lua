-- context: menu
-- Waits at the main menu for the first timeline marker of the menu music (spec/audio/ui.md UA6: the first `Lightning` marker is 26.2 s after the music's
-- start in the probe of `tests/oracle/audio/fmod_music_markers.py`). Run on our side only, by `ui_input_probe --audio --realtime`: the markers it saw are
-- written to `markers.jsonl` of the output folder.
P.emit("mark", { name = "wait_start" })
P.waitMs(32000)
P.emit("mark", { name = "wait_end" })
