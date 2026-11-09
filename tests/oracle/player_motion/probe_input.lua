-- Probe of the ways a script can make the stock player run without a key event (tools/oracle/player_motion_stock.py notes the result in
-- docs/parity/oracle.md, "Player motion"). For each mode the player stands, walks one direction for 60 updates with that mode, and the
-- run, sprint and speed readings are logged every 10 updates (ev "mode"). Also: do the update counter and the paused world agree.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local START = { 10690.5, 9377.5, 0 }

local function vec(x, y) return Vector2.new(x, y) end
local function reading(mode, i)
	Pz.log({ ev = "mode", mode = mode, i = i, run = Pz.call(p, "getVariableString", "isRunning"), spr = Pz.call(p, "getVariableString", "isSprinting"),
		fr = Pz.call(p, "isForceRun"), fs = Pz.call(p, "isForceSprint"), rn = Pz.call(p, "isRunning"), sp = Pz.call(p, "isSprinting"),
		x = p:getX(), y = p:getY(), an = Pz.call(p, "getAnimationStateName"), tog = Pz.call(getCore(), "isToggleToRun") })
end

local function trial(mode, apply, setup)
	Pz.tpHold(START[1], START[2], START[3], 60)
	Pz.wait(60)
	if setup then setup() end
	for i = 1, 60 do
		apply()
		Pz.wait(1)
		if i % 10 == 0 then reading(mode, i) end
	end
	Pz.call(p, "setAutoWalk", false)
	Pz.call(p, "setForceRun", false)
	Pz.call(p, "setForceSprint", false)
	Pz.wait(60)
end

local function walk() Pz.call(p, "setAutoWalk", true) Pz.call(p, "setAutoWalkDirection", vec(0.0, -1.95)) end
local function walkRun() Pz.call(p, "setAutoWalk", true) Pz.call(p, "setAutoWalkDirection", vec(0.0, -2.0)) end

trial("walk", walk)
trial("force_run", function() walkRun() Pz.call(p, "setForceRun", true) end)
trial("force_sprint", function() walkRun() Pz.call(p, "setForceSprint", true) end)
trial("force_run_toggle_option", function() walkRun() Pz.call(p, "setForceRun", true) end, function() Pz.call(getCore(), "setToggleToRun", true) end)
Pz.call(getCore(), "setToggleToRun", false)
trial("force_run_and_sprint", function() walkRun() Pz.call(p, "setForceRun", true) Pz.call(p, "setForceSprint", true) end)
trial("set_running", function() walkRun() Pz.call(p, "setRunning", true) end)

-- the world paused: does the tick event run, does the player move
local ticks, pausedTicks, state = 0, 0, "run"
local x0, t0
Events.OnTick.Add(function() ticks = ticks + 1 end)
Events.OnTickEvenPaused.Add(function()
	if state ~= "paused" then return end
	pausedTicks = pausedTicks + 1
	if pausedTicks >= 90 then
		Pz.log({ ev = "pause", moved = p:getX() - x0, ticks_during = ticks - t0, paused_ticks = pausedTicks, speed = UIManager.getSpeedControls():getCurrentGameSpeed() })
		UIManager.getSpeedControls():SetCurrentGameSpeed(1)
		state = "done"
	end
end)
Pz.tpHold(START[1], START[2], START[3], 60)
walk()
Pz.wait(20)
x0, t0 = p:getX(), ticks
UIManager.getSpeedControls():SetCurrentGameSpeed(0)
state = "paused"
while state ~= "done" do coroutine.yield() end
Pz.wait(10)
Pz.log({ ev = "resumed", moved = p:getX() - x0, ticks_after = ticks - t0 })
Pz.done()
