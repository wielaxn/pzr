-- Toggle-to-sprint (the option is on by default), the run key hold, and auto-walk (spec/sim/player-locomotion.md PL-I4, PL-I5).
-- A: tap the sprint key once, hold the move keys: does the player sprint without the sprint key down, and does the toggle end when the keys are released?
-- B: set the auto-walk flag, press a direction for 10 updates, release: does the player go on walking, in which direction, and does it stop when the flag is cleared?
-- C: tap the run key once (toggleToRun is off): no run expected.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local EAST = { "s", "d" }
local function tap(key) Pz.key(key, true) Pz.wait(3) Pz.key(key, false) Pz.wait(10) end
local function stand()
	Pz.tpHold(C.x, C.y, 0, 45)
	Pz.wait(60)
	p:getStats():set(CharacterStat.ENDURANCE, 1.0)
end

-- A. sprint toggle
stand()
tap("alt")
Pz.log({ ev = "toggle_after_tap", forceSprint = Pz.call(p, "isForceSprint"), forceRun = Pz.call(p, "isForceRun") })
Pz.rec("toggle_sprint_1")
M.hold(EAST, true)
Pz.wait(120)
Pz.log({ ev = "toggle_moving", sprinting = Pz.call(p, "isSprinting"), running = Pz.call(p, "isRunning"), state = Pz.call(p, "getCurrentStateName") })
M.release(EAST)
Pz.wait(40)
Pz.log({ ev = "toggle_released", forceSprint = Pz.call(p, "isForceSprint") })
M.hold(EAST, true)
Pz.wait(120)
Pz.log({ ev = "toggle_second_press", sprinting = Pz.call(p, "isSprinting"), running = Pz.call(p, "isRunning"), forceSprint = Pz.call(p, "isForceSprint") })
M.release(EAST)
Pz.wait(40)
Pz.rec(nil)

-- C. run key tap (no toggle)
stand()
tap("shift")
Pz.rec("toggle_run_tap")
M.hold(EAST, true)
Pz.wait(90)
Pz.log({ ev = "run_tap_moving", running = Pz.call(p, "isRunning"), forceRun = Pz.call(p, "isForceRun") })
M.release(EAST)
Pz.wait(30)
Pz.rec(nil)

-- B. auto-walk
stand()
Pz.call(p, "setAutoWalk", true)
Pz.rec("autowalk")
M.hold(EAST, true)
Pz.wait(10)
M.release(EAST)
Pz.wait(120)
Pz.log({ ev = "autowalk_after_release", x = p:getX(), y = p:getY(), moving = Pz.call(p, "isMoving"), autowalk = Pz.call(p, "isAutoWalk"), state = Pz.call(p, "getCurrentStateName") })
Pz.call(p, "setAutoWalk", false)
Pz.wait(60)
Pz.log({ ev = "autowalk_cleared", x = p:getX(), y = p:getY(), moving = Pz.call(p, "isMoving"), state = Pz.call(p, "getCurrentStateName") })
Pz.rec(nil)

-- D. an umbrella in the hand (the script flag EquippedNoSprint): the sprint key must play the run clip
stand()
local inv = p:getInventory()
local umb = inv:AddItem("Base.UmbrellaBlack")
p:setPrimaryHandItem(umb)
Pz.wait(20)
Pz.rec("umbrella_sprint")
M.hold({ "alt", "s", "d" }, true)
Pz.wait(120)
Pz.log({ ev = "umbrella_sprinting", sprinting = Pz.call(p, "isSprinting"), running = Pz.call(p, "isRunning"), state = Pz.call(p, "getCurrentStateName"), canSprint = Pz.call(p, "canSprint") })
M.release({ "alt", "s", "d" })
Pz.wait(40)
Pz.rec(nil)
p:setPrimaryHandItem(nil)
inv:Remove(umb)

-- E. the Athletic trait must not change the sprint speed (the multiplier of the player update is discarded)
stand()
local traits = p:getCharacterTraits()
local added = pcall(function() traits:add(CharacterTrait.ATHLETIC) end)
Pz.log({ ev = "athletic_added", ok = added, has = traits:get(CharacterTrait.ATHLETIC) })
Pz.wait(20)
M.run("athletic_sprint", { "alt", "s", "d" }, 8, 900, p:getX(), p:getY())
stand()
M.run("athletic_walk", { "s", "d" }, 8, 900, p:getX(), p:getY())
pcall(function() traits:remove(CharacterTrait.ATHLETIC) end)
if not Pz.suite then Pz.done() end
