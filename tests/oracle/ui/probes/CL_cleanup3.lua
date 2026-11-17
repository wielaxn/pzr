-- context: world
-- Cleanup measurements, part 3 (2026-11-15): the played character's current state while idle, walking, running, sneaking and aiming (the class name of the state object
-- and whether it equals the class's instance), and what `isFishing` does. Follows CL_cleanup.lua.
local function strip(v) return (string.gsub(tostring(v), "@%x+", "")) end
local p = getSpecificPlayer(0)
local function state(tag)
	local s = p:getCurrentState()
	local row = { tag = tag, value = strip(s), kind = type(s) }
	local okI, idle = pcall(function() return s == IdleState.instance() end)
	row.is_idle_instance = okI and tostring(idle) or "error"
	local okM, moving = pcall(function() return s == PlayerMovementState.instance() end)
	row.is_player_movement_instance = okM and tostring(moving) or "error"
	row.moving = tostring(p:isPlayerMoving())
	row.running = tostring(p:isRunning())
	row.sneaking = tostring(p:isSneaking())
	row.aiming = tostring(p:isAiming())
	P.emit("state", row)
end
P.wait(30)
state("idle")
P.keydown("w") P.wait(25) state("walk") P.keyup("w") P.wait(20)
state("idle_after_walk")
P.keydown("shift") P.keydown("w") P.wait(30) state("run") P.keyup("w") P.keyup("shift") P.wait(20)
P.key("c") P.wait(10)
P.keydown("w") P.wait(30) state("sneak") P.keyup("w") P.wait(20)
P.key("c") P.wait(10)
P.mouse(900, 300) P.wait(5)
P.mousedown(3) P.wait(20) state("aim") P.mouseup(3) P.wait(10)
state("idle_end")
P.emit("end", {})
