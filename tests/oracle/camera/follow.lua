-- Camera follow: the camera numbers at every event of every frame while the player stands, walks, runs and sprints in the open field,
-- and a look at the player's own position at the same events (does the camera use this update's position or the last one?).
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
M.quiet(true)
local CENTRE = M.CENTRE

local function leg(tag, keys, updates)
	Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
	Pz.wait(60)
	C.on(tag)
	Pz.wait(30)
	M.hold(keys, true)
	Pz.wait(updates)
	M.release(keys)
	Pz.wait(60)
	C.off()
end

leg("f_walk_e", { "s", "d" }, 240)
leg("f_run_e", { "shift", "s", "d" }, 240)
leg("f_sprint_e", { "alt", "s", "d" }, 240)
leg("f_walk_n", { "w", "d" }, 240)
leg("f_run_n", { "shift", "w", "d" }, 200)
leg("f_sprint_n", { "alt", "w", "d" }, 190)
Pz.key("c", true) Pz.wait(3) Pz.key("c", false) Pz.wait(30)
leg("f_sneak_n", { "w", "d" }, 240)
leg("f_sneakrun_n", { "shift", "w", "d" }, 200)
Pz.key("c", true) Pz.wait(3) Pz.key("c", false) Pz.wait(30)
if not Pz.suite then Pz.done() end
