-- context: menu
-- Audio trace scenario `title_lightning` (tools/audio/trace_stock.py): does the title screen's lightning flash follow the music's "Lightning" timeline marker? The
-- menu idles; a screenshot is taken about every 0.7 s from 6 s after the script starts to 30 s after it, each with a `shot` probe row that carries the wall-clock
-- time of the shot. The picture's mean brightness over time (analysed outside) is set against the music's start in the FMOD trace.
local function mark(name) P.emit("mark", { name = name }) end
mark("settle_start")
P.waitMs(6000)
mark("settle_end")
mark("shots_start")
for i = 1, 34 do
	P.emit("shot", { i = i })
	P.shot(string.format("t%02d", i))
	P.waitMs(300)
end
mark("shots_end")
mark("scenario_end")
