-- Movement during timed actions (spec/sim/action-animations.md AA-M, queue ANIM-HELD / EAT-SLOW): for each timed action kind and each gait the
-- shipped action is queued (a) while the character already walks, runs or sprints, (b) while it stands, and the walk starts 30 updates later.
-- One row per update: position, states, the walk speed variables, whether the action is still queued, its progress, the animation tracks. Input is
-- the update-exact auto-walk of tests/oracle/player_motion/replay.lua (the same vector rule as the keyboard). No sound: the client of
-- tools/oracle/client_motion.py is silenced. Never touches ~/Zomboid. Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label action_move --script tests/oracle/player_motion/action_move.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local LINE = M.EAST
local WINDOW = 160
local WALK_RATE, RUN_RATE = 1.95, 2.0

local GAITS = { walk = { rate = WALK_RATE, run = false, sprint = false }, run = { rate = RUN_RATE, run = true, sprint = false },
	sprint = { rate = RUN_RATE, run = true, sprint = true } }
local GAIT_ORDER = Pz.actionGaits or { "walk", "run", "sprint" }
local KEYS_MODE = Pz.actionKeys == true      -- real key events on the hidden display (xdotool) instead of the update-exact auto-walk
local KEY_SETS = { walk = { "s", "d" }, run = { "s", "d", "shift" } }
local keysDown = {}

local SIDE = 0.70710678          -- the screen's down-right diagonal is the world's +x direction
local currentGait = nil

-- the flags are applied before every update, as the key rule of replay.lua does: the game clears the force flags on its own
local function applyKeys()
	local want = {}
	for _, k in ipairs(KEY_SETS[currentGait or ""] or {}) do want[k] = true end
	for k in pairs(keysDown) do
		if not want[k] then Pz.key(k, false) keysDown[k] = nil end
	end
	for k in pairs(want) do
		if not keysDown[k] then Pz.key(k, true) keysDown[k] = true end
	end
end

local function applyMove()
	if KEYS_MODE then return applyKeys() end
	local gait = currentGait
	if not gait then
		Pz.call(p, "setAutoWalk", false)
		Pz.call(p, "setForceRun", false)
		Pz.call(p, "setForceSprint", false)
		return
	end
	local g = GAITS[gait]
	Pz.call(p, "setAutoWalk", true)
	Pz.call(p, "setAutoWalkDirection", Vector2.new(g.rate * SIDE, g.rate * SIDE))
	Pz.call(p, "setForceRun", g.run)
	Pz.call(p, "setForceSprint", g.sprint)
end

local function setMove(gait)
	currentGait = gait
	applyMove()
end

local function tracks()
	local out = {}
	for layer = 0, 2 do
		for ti = 0, 7 do
			local name = Pz.call(p, "dbgGetAnimTrackName", layer, ti)
			if name == nil or name == "" then break end
			out[#out + 1] = { layer, name, Pz.call(p, "dbgGetAnimTrackTime", layer, ti), Pz.call(p, "dbgGetAnimTrackWeight", layer, ti) }
		end
	end
	return out
end

local function doing() return ISTimedActionQueue.isPlayerDoingAction(p) end

local function progress()
	local ok, v = pcall(function()
		local q = ISTimedActionQueue.getTimedActionQueue(p)
		local a = q and q.queue and q.queue[1]
		return a and a.action and a.action:getJobDelta() or nil
	end)
	if ok then return v end
	return nil
end

local function row(tag, i, x0)
	Pz.log({ ev = "u", tag = tag, i = i, x = p:getX(), y = p:getY(), dx = p:getX() - x0, st = Pz.call(p, "getCurrentStateName"), act = Pz.call(p, "getActionStateName"),
		an = Pz.call(p, "getAnimationStateName"), doing = doing(), jd = progress(), perf = Pz.call(p, "getVariableString", "PerformingAction"),
		ws = Pz.call(p, "getVariableFloat", "WalkSpeed", -9), rs = Pz.call(p, "getVariableFloat", "RunSpeed", -9),
		slow = Pz.call(p, "getVariableString", "SlowingMovement"), ms = Pz.call(p, "getMoveSpeed"), mv = Pz.call(p, "getMovementSpeed"),
		run = Pz.call(p, "isRunning"), spr = Pz.call(p, "isSprinting"), mov = Pz.call(p, "isMoving"), ft = Pz.call(p, "getVariableString", "FoodType"),
		wp = Pz.call(p, "getVariableString", "Weapon"), tr = tracks() })
end

local function clean()
	setMove(nil)
	pcall(function() ISTimedActionQueue.clear(p) end)
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
	pcall(function() p:clearWornItems() p:getInventory():clear() end)
	pcall(function() p:getBodyDamage():RestoreToFullHealth() end)
	pcall(function() p:getStats():set(CharacterStat.ENDURANCE, 1.0) end)
	Pz.wait(2)
end

local function place()
	Pz.tpHold(LINE.x, LINE.y, 0, 60)
	p:setX(LINE.x) p:setY(LINE.y)
	Pz.call(p, "setForwardDirection", Vector2.new(1, 0))
	Pz.call(getCore(), "setToggleToRun", not KEYS_MODE)
	Pz.wait(60)
end

-- the kinds: queue() adds the shipped action and returns whether it was queued
local KINDS = {
	{ name = "none", queue = function() return false end },
	{ name = "eat", queue = function()
		local it = p:getInventory():AddItem("Base.Apple")
		ISTimedActionQueue.add(ISEatFoodAction:new(p, it, 1)) return true end },
	{ name = "drink", queue = function()
		local it = p:getInventory():AddItem("Base.WaterBottle")
		ISTimedActionQueue.add(ISDrinkFluidAction:new(p, it, 1)) return true end },
	{ name = "pills", queue = function()
		local it = p:getInventory():AddItem("Base.Pills")
		ISTimedActionQueue.add(ISTakePillAction:new(p, it)) return true end },
	{ name = "read", queue = function()
		local it = p:getInventory():AddItem("Base.BookCarpentry1")
		ISTimedActionQueue.add(ISReadABook:new(p, it)) return true end },
	{ name = "equip", queue = function()
		local it = p:getInventory():AddItem("Base.Axe")
		ISTimedActionQueue.add(ISEquipWeaponAction:new(p, it, 100, true, true)) return true end },
	{ name = "unequip", queue = function()
		local it = p:getInventory():AddItem("Base.Axe")
		p:setPrimaryHandItem(it) p:setSecondaryHandItem(it)
		ISTimedActionQueue.add(ISUnequipAction:new(p, it, 100)) return true end },
	{ name = "wear_jacket", queue = function()
		local it = p:getInventory():AddItem("Base.Jacket_Black")
		ISTimedActionQueue.add(ISWearClothing:new(p, it)) return true end },
	{ name = "wear_hat", queue = function()
		local it = p:getInventory():AddItem("Base.Hat_BaseballCap")
		ISTimedActionQueue.add(ISWearClothing:new(p, it)) return true end },
	{ name = "drop", queue = function()
		local it = p:getInventory():AddItem("Base.Hammer")
		local floor = ItemContainer.new("floor", nil, nil)
		ISTimedActionQueue.add(ISInventoryTransferAction:new(p, it, p:getInventory(), floor)) return true end },
}

local function runCase(kind, gait, timing)
	local tag = (KEYS_MODE and "k_" or "") .. kind.name .. "_" .. (gait or "stand") .. "_" .. timing
	clean()
	place()
	Pz.log({ ev = "case", tag = tag, kind = kind.name, gait = gait, timing = timing })
	local x0 = p:getX()
	local i = 0
	local function step() applyMove() Pz.wait(1) i = i + 1 row(tag, i, x0) end
	local queued = false
	if timing == "moving" then
		setMove(gait)
		for _ = 1, 40 do step() end            -- steady state before the action
		local ok, err = pcall(function() queued = kind.queue() end)
		Pz.log({ ev = "queued", tag = tag, i = i, ok = ok, err = (not ok) and tostring(err) or nil, queued = queued })
	else
		local ok, err = pcall(function() queued = kind.queue() end)
		Pz.log({ ev = "queued", tag = tag, i = i, ok = ok, err = (not ok) and tostring(err) or nil, queued = queued })
		for _ = 1, 30 do step() end            -- the action runs standing
		setMove(gait)
		Pz.log({ ev = "move_start", tag = tag, i = i })
	end
	for _ = 1, WINDOW do step() end
	setMove(nil)
	for _ = 1, 30 do step() end
	Pz.log({ ev = "case_end", tag = tag, doing = doing() })
	clean()
end

-- the baseline without an action, then every kind
for _, gait in ipairs(GAIT_ORDER) do runCase(KINDS[1], gait, "moving") end
for k = 2, #KINDS do
	for _, gait in ipairs(GAIT_ORDER) do
		runCase(KINDS[k], gait, "moving")
		runCase(KINDS[k], gait, "standing")
	end
end
if not Pz.suite then Pz.done() end
