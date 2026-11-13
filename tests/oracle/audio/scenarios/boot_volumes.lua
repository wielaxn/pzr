-- context: menu
-- Observation scenario for the volume options at start (run with `ui_oracle.py --audio-trace FILE --option soundVolume=5 --option musicVolume=3 ...`; see
-- spec/audio/ui.md, rule UA4): the menu idles for a while so the trace holds the boot's volume commands and the first sounds of the menu.
P.waitMs(6000)
P.emit("mark", { name = "scenario_end" })
