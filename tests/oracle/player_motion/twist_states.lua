-- The spine twist in other states (spec/render/animation-clips.md AC19a; QUESTIONS anim.twist.switches.001): the twist value of the player while
-- the aim input is held with the pointer far off the body (the twist switch is on and the twist reaches its clamp), then the same while the player
--   a. performs a timed action (eating),   b. is knocked down and gets up,   c. swings a weapon (left button),   d. is hit (hit reaction).
-- The twist value alone does not show the switch (the angles step with the switch off too: sneaking turns), so the run needs the bone agent of
-- .local/oracle-hooks (JAVA_TOOL_OPTIONS=-javaagent:...bonedump2.jar=<dir>): `snap(tag)` asks for a dump (a `shot` request, the world not paused) and the dump
-- says whether the character allows the twist and with what weight. One line per update is logged as well. The pointer is a real pointer on the hidden display
-- (steady states only); the actions are started through the Lua API. Never touches ~/Zomboid. Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label twist_states --script tests/oracle/player_motion/twist_states.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local START = { 10690.5, 9377.5, 0 }
local AIM_OFFSET = { 400, 0 }           -- pointer 400 px right of the character on the screen
local AIM_RISE = 93                     -- the aim origin is about 93 pixels above the feet (player-aiming AIM-F4)

local function screenPoint()
	local x = IsoUtils.XToScreen(p:getX(), p:getY(), p:getZ(), 0) - getCameraOffX()
	local y = IsoUtils.YToScreen(p:getX(), p:getY(), p:getZ(), 0) - getCameraOffY() - AIM_RISE
	return math.floor(x + AIM_OFFSET[1] + 0.5), math.floor(y + AIM_OFFSET[2] + 0.5)
end

local function line(tag, i)
	Pz.log({ ev = "tw", tag = tag, i = i, tw = Pz.call(p, "getTwist"), aa = Pz.call(p, "getAnimAngle"), ang = Pz.call(p, "getDirectionAngle"),
		asd = Pz.call(p, "getAnimAngleStepDelta"), atd = Pz.call(p, "getAnimAngleTwistDelta"), act = Pz.call(p, "getActionStateName"),
		st = Pz.call(p, "getCurrentStateName"), an = Pz.call(p, "getAnimationStateName"), aim = Pz.call(p, "isAiming"),
		down = p:isOnFloor(), ko = Pz.call(p, "isKnockedDown"), perf = Pz.call(p, "getVariableString", "PerformingAction") })
end

local function watch(tag, n, from)
	for i = from or 0, (from or 0) + n - 1 do
		Pz.wait(1)
		line(tag, i)
	end
end

local function idle(cap)
	local n0 = Pz.n()
	while Pz.n() - n0 < cap do
		if Pz.call(p, "getCurrentStateName") == "IdleState" and not p:isOnFloor() and not p:isbFalling() then return Pz.n() - n0 end
		Pz.wait(1)
	end
	return -1
end

local function place()
	Pz.tpHold(START[1], START[2], START[3], 60)
	p:setX(START[1]) p:setY(START[2])
	Pz.call(p, "setForwardDirection", Vector2.new(0.7071, 0.7071))
	Pz.call(getCore(), "setToggleToRun", true)
	p:getBodyDamage():RestoreToFullHealth()
	p:getStats():set(CharacterStat.ENDURANCE, 1.0)
	Pz.wait(60)
end

local function aimOn()
	local x, y = screenPoint()
	Pz.mouse(x, y)
	Pz.mouseButton(3, true)
	Pz.wait(30)
end

local function aimOff()
	Pz.mouseButton(3, false)
	Pz.wait(30)
end

local function snap(tag)
	Pz.shot(tag)
	Pz.log({ ev = "snap", tag = tag, act = Pz.call(p, "getActionStateName"), st = Pz.call(p, "getCurrentStateName"), aim = Pz.call(p, "isAiming"),
		ko = Pz.call(p, "isKnockedDown"), perf = Pz.call(p, "getVariableString", "PerformingAction"), tw = Pz.call(p, "getTwist") })
end

local function runCase(tag, action)
	place()
	Pz.log({ ev = "case", tag = tag })
	aimOn()
	watch(tag .. "_aim", 40)
	snap(tag .. "_aim")
	action(tag)
	watch(tag .. "_after", 60)
	snap(tag .. "_after")
	aimOff()
	idle(900)
end

-- a. timed action while aiming: eat an apple (the shipped eat action does not stop on aim)
runCase("eat", function(tag)
	local item = p:getInventory():AddItem("Base.Apple")
	ISTimedActionQueue.add(ISEatFoodAction:new(p, item, 1))
	Pz.wait(60)
	snap(tag .. "_action60")
	local i = 0
	while i < 400 do
		Pz.wait(1)
		i = i + 1
		if i > 5 and not ISTimedActionQueue.isPlayerDoingAction(p) then break end
	end
end)

-- b. knocked down, then the get-up (the flag a critical hit or a vehicle sets), with the aim input still held
runCase("knockdown", function(tag)
	p:setKnockedDown(true)
	p:setReanimateTimer(60.0)
	Pz.wait(25)
	snap(tag .. "_down25")
	local snapped = false
	local i = 0
	while i < 600 do
		Pz.wait(1)
		i = i + 1
		if Pz.call(p, "getCurrentStateName") == "PlayerGetUpState" and not snapped then snapped = true snap(tag .. "_getup") end
		if i > 10 and Pz.call(p, "getCurrentStateName") == "IdleState" and not p:isOnFloor() then break end
	end
end)

-- c. a swing with a weapon in the hands (left button while the aim input is held)
runCase("swing", function(tag)
	local w = p:getInventory():AddItem("Base.Hammer")
	p:setPrimaryHandItem(w)
	Pz.wait(10)
	Pz.mouseButton(1, true)
	Pz.wait(2)
	Pz.mouseButton(1, false)
	Pz.wait(12)
	snap(tag .. "_swing12")
	Pz.wait(20)
	snap(tag .. "_swing32")
	pcall(function() p:setPrimaryHandItem(nil) p:getInventory():Remove(w) end)
end)
Pz.done()
