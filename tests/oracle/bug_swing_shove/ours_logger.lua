-- BUG-DOUBLE-SWING and BUG-SHOVE-LOOK, our side (harness author, 2026-11-23): one row per update of the played character through the public Lua surface, kept in memory
-- and written to `bug_swing_rows.txt` of the cache's Lua folder when `BUGSWING_DUMP()` is called. Loaded by ours_run.py through the window-checks driver's `exec`
-- (`return loadstring(...)()` of this file). Every call is guarded: a method this client does not offer is a `nil` field, not an error.
-- Columns (tab separated): k (the logger's own update count), ms (the wall clock), x, y, the state name, the melee delay, then name=value for each of the probes below.
local p = getSpecificPlayer(0)
BUGSWING_ROWS = {}
BUGSWING_EVENTS = {}
local k = 0
local function try(f, ...)
	local ok, v = pcall(f, ...)
	if ok then return v end
	return nil
end
local function s(v) if v == nil then return "nil" end if type(v) == "number" then return string.format("%.4f", v) end return tostring(v) end
local BOOLS = { "AttackAnim", "ShoveAnim", "StompAnim", "initiateAttack", "bDoShove", "isAttacking", "Aim", "isMoving", "isRunning", "isSprinting", "AimFloorAnim", "CriticalHit", "bAimAtFloor" }
local STRINGS = { "Weapon", "AttackType", "ZombieHitReaction" }
local FLOATS = { "CombatSpeed", "AttackVariationX", "AttackVariationY" }
local METHODS = { "isAttackStarted", "isInitiateAttack", "isDoShove", "isDoStomp", "isAiming", "isRunning", "isSprinting", "isAimAtFloor", "isAttacking", "isPerformingAttackAnimation" }
local function row()
	k = k + 1
	local parts = { k, getTimestampMs and getTimestampMs() or 0, s(p:getX()), s(p:getY()), s(try(function() return p:getCurrentStateName() end)), s(try(function() return p:getMeleeDelay() end)) }
	for _, n in ipairs(BOOLS) do parts[#parts + 1] = "b." .. n .. "=" .. s(try(function() return p:getVariableBoolean(n) end)) end
	for _, n in ipairs(STRINGS) do parts[#parts + 1] = "s." .. n .. "=" .. s(try(function() return p:getVariableString(n) end)) end
	for _, n in ipairs(FLOATS) do parts[#parts + 1] = "f." .. n .. "=" .. s(try(function() return p:getVariableFloat(n, -999) end)) end
	for _, n in ipairs(METHODS) do parts[#parts + 1] = "m." .. n .. "=" .. s(try(function() return p[n](p) end)) end
	BUGSWING_ROWS[#BUGSWING_ROWS + 1] = table.concat(parts, "\t")
end
Events.OnPlayerUpdate.Add(function(chr) if chr == p then row() end end)
for _, name in ipairs({ "OnWeaponSwing", "OnWeaponSwingHitPoint", "OnPlayerAttackFinished" }) do
	if Events[name] then Events[name].Add(function(chr) if chr == p then BUGSWING_EVENTS[#BUGSWING_EVENTS + 1] = name .. "@" .. k end end) end
end
function BUGSWING_DUMP()
	local w = getFileWriter("bug_swing_rows.txt", true, false)
	w:write(table.concat(BUGSWING_ROWS, "\n") .. "\n#events " .. table.concat(BUGSWING_EVENTS, " ") .. "\n")
	w:close()
	return #BUGSWING_ROWS
end
function BUGSWING_RESET() BUGSWING_ROWS = {} BUGSWING_EVENTS = {} k = 0 end
return "logger on"
