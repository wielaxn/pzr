-- Player values that the zombie senses read (spec/sim/player-stealth.md PH1 to PH3, PH10): the movement of the last frame by gait (the term of the spot chance
-- that is compared with exactly 0.5, 1.0 and 1.5), the sneak limp scale with a leg wound, the endurance cost of sneaking, and the spot flags with no zombie.
-- Real key events (the key path), endurance reset to full before every stretch. Never touches ~/Zomboid. Run inside stealth_client.lua or alone:
--   python3 tools/oracle/client_motion.py --accept-tos --label stealth_values --script tests/oracle/player/stealth_values.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local function tap(key) Pz.key(key, true) Pz.wait(3) Pz.key(key, false) Pz.wait(40) end

local function movement()
	local v = Pz.call(p, "getMovementLastFrame")
	if v == nil then return nil end
	return { x = v:getX(), y = v:getY(), length = v:getLength() }
end

local function reading(tag, extra)
	local row = { ev = "stealth_value", tag = tag, movement = movement(), sneaking = Pz.call(p, "isSneaking"), moving = Pz.call(p, "isMoving"),
		running = Pz.call(p, "isRunning"), sprinting = Pz.call(p, "isSprinting"), walk = Pz.call(p, "getVariableFloat", "WalkSpeed", -99),
		run = Pz.call(p, "getVariableFloat", "RunSpeed", -99), limp = Pz.call(p, "getVariableFloat", "sneakLimpSpeedScale", -99),
		injury = Pz.call(p, "getVariableFloat", "WalkInjury", -99), endurance = p:getStats():get(CharacterStat.ENDURANCE),
		seen = Pz.call(p, "isbSeenThisFrame"), could = Pz.call(p, "isbCouldBeSeenThisFrame"), speed = extra and extra.speed }
	Pz.log(row)
end

-- hold the keys for `n` updates (after 30 of settling) and read the movement of the last frame at the end; the speed over the last 40 updates
local function stretch(tag, keys, n)
	Pz.tpHold(C.x, C.y, 0, 45)
	Pz.wait(60)
	p:getStats():set(CharacterStat.ENDURANCE, 1.0)
	local e0 = p:getStats():get(CharacterStat.ENDURANCE)
	M.hold(keys, true)
	Pz.wait(n - 40)
	local x0, y0 = p:getX(), p:getY()
	Pz.wait(40)
	local sp = math.sqrt((p:getX() - x0) ^ 2 + (p:getY() - y0) ^ 2) / (40 / 60)
	reading(tag, { speed = sp })
	local e1 = p:getStats():get(CharacterStat.ENDURANCE)
	Pz.log({ ev = "endurance_drop", tag = tag, start = e0, now = e1, updates = n })
	M.release(keys)
	Pz.wait(30)
end

-- 1. the movement of the last frame by gait (standing, walk, run, sprint; then the same sneaking)
for _, stance in ipairs({ "stand", "sneak" }) do
	if stance == "sneak" and not Pz.call(p, "isSneaking") then tap("c") end
	reading(stance .. "_still")
	stretch(stance .. "_walk", { "s", "d" }, 150)
	stretch(stance .. "_run", { "shift", "s", "d" }, 150)
	stretch(stance .. "_sprint", { "alt", "s", "d" }, 150)
end
if Pz.call(p, "isSneaking") then tap("c") end

-- 2. a wounded leg: the walk variable, the sneak limp scale, the speed (sneaking and not); a fractured lower leg and a deep wound of the upper leg
local function heal()
	p:getBodyDamage():RestoreToFullHealth()
	for _, n in ipairs({ "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R" }) do
		local bp = p:getBodyDamage():getBodyPart(BodyPartType[n])
		bp:setStiffness(0)
		bp:setFractureTime(0)
	end
end
for _, injury in ipairs({ "none", "scratch", "fracture_lower_left" }) do
	heal()
	if injury == "scratch" then p:getBodyDamage():getBodyPart(BodyPartType.UpperLeg_L):setScratched(true, true)
	elseif injury == "fracture_lower_left" then p:getBodyDamage():getBodyPart(BodyPartType.LowerLeg_L):setFractureTime(30) end
	Pz.wait(5)
	for _, stance in ipairs({ "stand", "sneak" }) do
		if stance == "sneak" and not Pz.call(p, "isSneaking") then tap("c") end
		if stance == "stand" and Pz.call(p, "isSneaking") then tap("c") end
		stretch("limp_" .. injury .. "_" .. stance .. "_walk", { "s", "d" }, 150)
	end
end
heal()
if Pz.call(p, "isSneaking") then tap("c") end
if not Pz.suite then Pz.done() end
