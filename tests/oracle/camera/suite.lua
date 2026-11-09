-- All camera scripts in one session (tests/oracle/camera/README in spec/render/camera.md, Harness). The mods records everything under tags; the checkers read the tags.
Pz.suite = true
local order = { "follow.lua", "zoom.lua", "rates.lua", "wheel.lua", "aim.lua", "pause.lua", "misc1.lua", "autozoom2.lua", "mech.lua", "resize.lua", "cull.lua", "aim_rates.lua", "drive.lua", "death.lua" }
for _, name in ipairs(order) do
	Pz.log({ ev = "suite_begin", file = name })
	local C = Pz.lib("camlib.lua")
	C.goto_zoom(1.0)
	Pz.dofile(name)
	Pz.log({ ev = "suite_end", file = name })
	if name == "resize.lua" then getCore():setResolution("1280x720") end
	Pz.wait(60)
end
Pz.done()
