-- context: menu
-- Spec: spec/ui/boot-and-flow.md B6, B7, B22, B23 and spec/ui/events.md. Per-frame events of the main menu: which fire, with what arguments, in what order inside a frame,
-- how many per second. OnTickEvenPaused / OnTick are included to show they do NOT fire in the menu.
local names = { "OnFETick", "OnRenderTick", "OnPreUIDraw", "OnPostUIDraw", "OnTick", "OnTickEvenPaused", "OnPostRender", "OnPlayerUpdate", "OnMouseMove" }
local seq, counts, firstArgs = {}, {}, {}
for _, n in ipairs(names) do counts[n] = 0 end
for _, n in ipairs(names) do
	Events[n].Add(function(...)
		counts[n] = counts[n] + 1
		if #seq < 60 then seq[#seq + 1] = n .. "@" .. P.frame() end
		if counts[n] <= 3 then firstArgs[#firstArgs + 1] = { n, select("#", ...), tostring((...)), type((...)) } end
	end)
end
local f0, t0 = P.frame(), P.ms()
P.wait(180)
local f1, t1 = P.frame(), P.ms()
P.emit("menu_frame_events", { frames = f1 - f0, ms = t1 - t0, counts = counts, firstArgs = firstArgs, firstSeq = seq })
