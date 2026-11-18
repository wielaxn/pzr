-- WPN-PROBE-MELEE-3 on the stock client (spec/sim/weapon-melee.md WM2, WM3, WM4, WM5; ledger weapon.melee.state.001, weapon.melee.delay.001, queue
-- weapon.melee.timing.001): from the start of the attack to its collision moment, its end and the block of movement, per weapon type and combat speed.
-- The press is a real mouse click (Pz.button) with the aim key held, as tests/oracle/player/combat_client.lua does; the click reaches the game 1 to 3 updates
-- after the script's update (oracle.md, "What Lua cannot do"), so the time is measured from the event OnWeaponSwing (the attack state's entry) and the press
-- to that event is logged apart. One "m3_swing" line per swing (events with the update of each, relative to the swing start; the variables read at the start),
-- one "m3_u" line per update of the window (state names, the attack and block flags, the melee delay getters that exist). The combat speed is not set: it is
-- read from the variable (CombatSpeed) and moved by the skill level of the weapon's perk (the levels 0, 5, 10 are set with the debug setter). Run (alone):
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label melee3 --script tests/oracle/weapons/melee_timing.lua --seconds 2400
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
Pz.call(p, "setGodMod", true)
local function S(v) if v == nil then return "nil" end return tostring(v) end

local PERKS = { "Axe", "Blunt", "SmallBlunt", "LongBlade", "SmallBlade", "Spear" }
local function setSkills(level)
	for _, name in ipairs(PERKS) do
		local perk = Perks and Perks[name]
		if perk then
			pcall(function() p:setPerkLevelDebug(perk, level) end)
		end
	end
	local out = {}
	for _, name in ipairs(PERKS) do
		local perk = Perks and Perks[name]
		out[#out + 1] = name .. "=" .. S(perk and Pz.call(p, "getPerkLevel", perk))
	end
	Pz.log({ ev = "m3_skills", asked = level, levels = table.concat(out, ",") })
end

-- the events, with the update of each
local win = { u0 = nil, ev = {} }
local function mark(name, extra) if win.u0 then win.ev[#win.ev + 1] = name .. "@" .. (Pz.n() - win.u0) .. (extra or "") end end
local startVars
Events.OnWeaponSwing.Add(function(chr, weapon) if chr == p then win.swingAt = Pz.n() win.atSwing = startVars() mark("swing") end end)
Events.OnWeaponSwingHitPoint.Add(function(chr, weapon) if chr == p then win.atHit = startVars() mark("hitpoint") end end)
Events.OnHitZombie.Add(function(z, attacker, part, weapon) if attacker == p then mark("hitzombie") end end)
Events.OnPlayerAttackFinished.Add(function(chr, weapon) if chr == p then mark("finished") end end)
pcall(function() Events.OnWeaponHitCharacter.Add(function(attacker, target, weapon, damage) if attacker == p then mark("hitchar", ":" .. S(damage)) end end) end)

local GETTERS = { "getMeleeDelay", "getAttackDelay", "getRecoilDelay", "getMeleeDelayValue" }
local FLOATS = { "CombatSpeed", "AttackVariationX", "AttackVariationY" }
local STRINGS = { "Weapon", "AttackType", "ZombieHitReaction" }
local BOOLS = { "AttackAnim", "ShoveAnim", "StompAnim", "CriticalHit", "AimFloorAnim", "AttackFromBehind", "BlockMovement", "isAttacking", "bAttack" }
local function bools()
	local t = {}
	for _, v in ipairs(BOOLS) do local x = Pz.call(p, "getVariableBoolean", v) if x then t[#t + 1] = v end end
	return table.concat(t, ",")
end
function startVars()
	local r = {}
	for _, v in ipairs(FLOATS) do r[v] = Pz.call(p, "getVariableFloat", v, -999) end
	for _, v in ipairs(STRINGS) do r[v] = Pz.call(p, "getVariableString", v) end
	r.flags = bools()
	return r
end

local function aim_east()
	Pz.mouse(900, 360)
	Pz.key("ctrl", true)
	Pz.wait(20)
end
local function unaim() Pz.key("ctrl", false) Pz.wait(4) end
local function settle() Pz.tpHold(C.x, C.y, 0, 45) Pz.wait(30) end

local function equip(name, both)
	local item = instanceItem(name)
	p:getInventory():AddItem(item)
	Pz.call(p, "setPrimaryHandItem", item)
	Pz.call(p, "setSecondaryHandItem", both and item or nil)
	return item
end

-- a zombie that was hit bites the god-mode player some updates later and the bite reaction can stay for good once the zombie is removed: the zombie is
-- removed as soon as the collision moment has passed, and a stuck reaction is waited out and then cleared by its variables
local function recover(tag)
	for i = 1, 4 do
		if Pz.call(p, "getCurrentStateName") ~= "PlayerHitReactionState" then return true end
		Pz.wait(30)
		if i == 2 then Pz.call(p, "setHitReaction", "") Pz.call(p, "setVariable", "hitreaction", "") end
		if i == 3 then Pz.tpHold(C.x, C.y, 0, 45) end
	end
	local ok = Pz.call(p, "getCurrentStateName") ~= "PlayerHitReactionState"
	Pz.log({ ev = "m3_recover", tag = tag, ok = ok, st = Pz.call(p, "getCurrentStateName") })
	return ok
end

-- one swing: target at `dist` in front (standing or lying), one click or one press of the shove key, a window of `span` updates logged
local function swing(tag, how, dist, lying, span)
	Pz.call(p:getStats(), "set", CharacterStat.ENDURANCE, 1.0)
	recover(tag)
	local f = p:getForwardDirection()
	local fx, fy = f:getX(), f:getY()
	local z = Pz.addZombie(p:getX() + dist * fx, p:getY() + dist * fy, 0, "Generic01")
	if not z then Pz.log({ ev = "m3_swing", tag = tag, err = "no zombie" }) return end
	Pz.track({ z })     -- quiet() removes every untracked zombie at each update (the world's own would bite the god-mode player and leave it in the death reaction)
	Pz.call(z, "setCanWalk", false) Pz.call(z, "setUseless", true) Pz.call(z, "setHealth", 1000)
	Pz.call(z, "setForwardDirection", Vector2.new(-fx, -fy))
	if lying then Pz.call(z, "setOnFloor", true) Pz.call(z, "setKnockedDown", true) end
	Pz.wait(20)
	win = { u0 = Pz.n(), ev = {} }
	local before = startVars()
	local mel = {}
	for _, g in ipairs(GETTERS) do mel[g] = Pz.call(p, g) end
	Pz.log({ ev = "m3_before", tag = tag, st = Pz.call(p, "getCurrentStateName"), an = Pz.call(p, "getAnimationStateName"), melee = mel })
	local t0 = Pz.n()
	if how == "shove" then Pz.key("space", true) Pz.wait(4) Pz.key("space", false) else Pz.button(true) Pz.wait(4) Pz.button(false) end
	local rows = {}
	local sw0, removed, hitAt = nil, false, nil
	for i = 1, span do
		if win.swingAt and not sw0 then sw0 = win.swingAt end
		for _, e in ipairs(win.ev) do if e:find("^hitpoint") then hitAt = hitAt or Pz.n() end end
		if not removed and ((hitAt and Pz.n() - hitAt >= 4) or i > 70) then M.removeZombie(z) Pz.track({}) removed = true end
		local r = { ev = "m3_u", tag = tag, i = Pz.n() - t0, st = Pz.call(p, "getCurrentStateName"), an = Pz.call(p, "getAnimationStateName"), fl = bools(),
			bm = Pz.call(p, "isBlockMovement"), cs = Pz.call(p, "getVariableFloat", "CombatSpeed", -999) }
		for _, g in ipairs(GETTERS) do local v = Pz.call(p, g) if v ~= nil then r[g] = v end end
		Pz.log(r)
		Pz.wait(1)
	end
	local after = startVars()
	Pz.log({ ev = "m3_swing", tag = tag, how = how, dist = dist, lying = lying and true or false, pressAt = t0, swingAt = win.swingAt, pressToSwing = win.swingAt and (win.swingAt - t0) or nil,
		events = table.concat(win.ev, " "), before = before, atSwing = win.atSwing, atHit = win.atHit, zhealth = Pz.call(z, "getHealth"), zhit = Pz.call(z, "getHitReaction") })
	win = { u0 = nil, ev = {} }
	if not removed then M.removeZombie(z) Pz.track({}) end
	Pz.wait(6)
end

-- a weapon at a skill level: reps swings (the attack kind is drawn at random, so the kinds mix; AttackType is logged per swing)
local function weaponRows(label, item, both, levels, reps, dist, span)
	for _, level in ipairs(levels) do
		settle()
		setSkills(level)
		equip(item, both)
		aim_east()
		for rep = 1, reps do swing(label .. ".L" .. level .. ".r" .. rep, "click", dist, false, span) end
		Pz.key("ctrl", false)
	end
end

-- Pz.m3GapOnly: only the melee delay part (a short run)
if not Pz.m3GapOnly then
local WEAPONS = {
	{ "bat_both", "Base.BaseballBat", true, { 0, 5, 10 }, 4, 1.0, 130 },
	{ "bat_one", "Base.BaseballBat", false, { 0, 10 }, 3, 1.0, 130 },
	{ "axe_both", "Base.Axe", true, { 0, 10 }, 3, 1.0, 130 },
	{ "knife", "Base.KitchenKnife", false, { 0, 5, 10 }, 4, 0.9, 110 },
	{ "machete", "Base.Machete", false, { 0, 10 }, 3, 1.0, 130 },
	{ "hammer", "Base.Hammer", false, { 0, 10 }, 3, 1.0, 130 },
	{ "sledge_both", "Base.Sledgehammer", true, { 0, 10 }, 3, 1.0, 230 },
	{ "spear_both", "Base.SpearCrafted", true, { 0, 10 }, 3, 1.0, 140 },
}
for _, w in ipairs(WEAPONS) do
	Pz.log({ ev = "m3_weapon", label = w[1] })
	weaponRows(w[1], w[2], w[3], w[4], w[5], w[6], w[7])
end

-- the swing at a target lying on the floor (bat in both hands, knife): the press chooses the floor node or the stomp
for _, w in ipairs({ { "bat_both", "Base.BaseballBat", true }, { "knife", "Base.KitchenKnife", false } }) do
	settle() setSkills(5) equip(w[2], w[3]) aim_east()
	for rep = 1, 3 do swing(w[1] .. ".lying.r" .. rep, "click", 0.7, true, 130) end
	Pz.key("ctrl", false)
end

-- the shove with bare hands and with a bat in the hands, standing and lying (the stomp)
settle() setSkills(5)
pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
aim_east() unaim()
for rep = 1, 4 do swing("shove_bare.r" .. rep, "shove", 0.9, false, 70) end
for rep = 1, 3 do swing("stomp_bare.r" .. rep, "shove", 0.7, true, 90) end
equip("Base.BaseballBat", true)
for rep = 1, 3 do swing("shove_bat.r" .. rep, "shove", 0.9, false, 70) end

end

-- the melee delay: a click at nothing (the miss node), then a second click `gap` updates after the attack animation flag (AttackAnim) went off; the delay
-- value (getMeleeDelay) falls 0.5 an update from its start (12 for the bat), so a press with a gap under 24 updates tests whether the press is refused,
-- queued or taken. Logged: the swing events of the pair with their updates, and the delay value at the second press.
settle() setSkills(5) equip("Base.BaseballBat", true) aim_east()
for _, gap in ipairs({ 0, 6, 12, 18, 22, 24, 26, 30 }) do
	win = { u0 = Pz.n(), ev = {} }
	local f0 = Pz.n()
	Pz.button(true) Pz.wait(4) Pz.button(false)
	local seen, w = false, 0
	while w < 200 do
		local on = Pz.call(p, "getVariableBoolean", "AttackAnim")
		if on then seen = true elseif seen then break end
		Pz.wait(1) w = w + 1
	end
	local endedAt = Pz.n() - f0
	Pz.wait(gap)
	local pre = #win.ev
	local secondPress = Pz.n() - f0
	local delayAtPress = Pz.call(p, "getMeleeDelay")
	Pz.button(true) Pz.wait(4) Pz.button(false)
	Pz.wait(40)
	local swings = 0
	for _, e in ipairs(win.ev) do if e:find("^swing") then swings = swings + 1 end end
	Pz.log({ ev = "m3_gap", gap = gap, endedAt = endedAt, secondPress = secondPress, delayAtPress = delayAtPress, swings = swings, events = table.concat(win.ev, " ") })
	win = { u0 = nil, ev = {} }
	Pz.wait(60)
end
Pz.key("ctrl", false)
if not Pz.suite then Pz.done() end
