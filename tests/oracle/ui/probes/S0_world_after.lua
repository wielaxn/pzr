-- context: world
-- S0 probe, part 2 (world): the state of the live world some seconds after the start, and the clock's rate over 600 frames. Needs S0_start_hooks.lua first
-- (it defines PZR_S0_snap). Rows: s0_snap with the tags settled_1 and settled_2, s0_clock.
PZR_S0_snap("settled_1")
local gt = getGameTime()
local age0, tod0, f0, ms0 = gt:getWorldAgeHours(), gt:getTimeOfDay(), P.frame(), P.ms()
P.wait(600)
PZR_S0_snap("settled_2")
P.emit("s0_clock", { frames = P.frame() - f0, wall_ms = P.ms() - ms0, world_age_hours_delta = gt:getWorldAgeHours() - age0, time_of_day_delta = gt:getTimeOfDay() - tod0,
	frames_per_second = (P.frame() - f0) * 1000 / math.max(1, P.ms() - ms0) })
