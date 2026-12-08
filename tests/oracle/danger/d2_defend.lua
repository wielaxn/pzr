-- DANGER-PROBE-2 on the stock client (-debug, solo, the player NOT in god mode, naked): the player's defence at a landing. Pz.d2 = { n = trials per cell, cells = { names } }.
-- One zombie 0.7 tiles in front of the standing player (facing +x, hands as the cell says). One row per trial (`d2`): the reaction texts the player shows in order with their update
-- (`react`), the zombie's state changes with their update (`zs`), whether a wound landed (kind, part), the player's state and animation state at the first reaction, the moodle
-- levels and the perk levels as set, the attackers read. Cells (name: what is held, skills): see CELLS.
local L = Pz.lib("crowd_lib.lua")
local M, p, C = L.M, L.p, L.C
local G = Pz.d2 or { n = 6, cells = { "hands" } }
local bd = p:getBodyDamage()
local function S(v) if v == nil then return "nil" end return tostring(v) end
local PERKS = { "Axe", "Blunt", "SmallBlunt", "LongBlade", "SmallBlade", "Spear", "Aiming" }
local function setSkills(level)
	for _, name in ipairs(PERKS) do local perk = Perks and Perks[name] if perk then pcall(function() p:setPerkLevelDebug(perk, level) end) end end
end
local function setPhys(f, s)
	pcall(function() p:setPerkLevelDebug(Perks.Fitness, f) end)
	pcall(function() p:setPerkLevelDebug(Perks.Strength, s) end)
end
local CELLS = {
	hands = { item = nil, skill = 0, f = 5, s = 5 },
	hands_f0s0 = { item = nil, skill = 0, f = 0, s = 0 },
	hands_f10s10 = { item = nil, skill = 0, f = 10, s = 10 },
	hammer_l0 = { item = "Base.Hammer", skill = 0, f = 5, s = 5 },
	hammer_l5 = { item = "Base.Hammer", skill = 5, f = 5, s = 5 },
	axe2h_l0 = { item = "Base.Axe", two = true, skill = 0, f = 5, s = 5 },
	axe2h_l5 = { item = "Base.Axe", two = true, skill = 5, f = 5, s = 5 },
	pistol = { item = "Base.Pistol", skill = 0, f = 5, s = 5 },
	rifle = { item = "Base.HuntingRifle", two = true, skill = 0, f = 5, s = 5 },
	spear = { item = "Base.SpearCrafted", two = true, skill = 0, f = 5, s = 5 },
	sledge = { item = "Base.Sledgehammer", two = true, skill = 0, f = 5, s = 5 },
	hands_endu2 = { item = nil, skill = 0, f = 5, s = 5, endurance = 0.45 },
	hands_tired2 = { item = nil, skill = 0, f = 5, s = 5, fatigue = 0.6 },
}
local KINDS = { { "bitten", "b" }, { "isCut", "c" }, { "scratched", "s" }, { "isDeepWounded", "d" } }
local function partList()
	local parts = Pz.call(bd, "getBodyParts")
	local out = {}
	if parts then for i = 0, parts:size() - 1 do out[#out + 1] = parts:get(i) end end
	return out
end
local function snap()
	local out = {}
	for i, bp in ipairs(partList()) do
		local k = ""
		for _, kk in ipairs(KINDS) do if Pz.call(bp, kk[1]) then k = k .. kk[2] end end
		out[i] = { k = k, name = S(Pz.call(bp, "getType")) }
	end
	return out
end
local function woundNow(before)
	for i, a in ipairs(snap()) do if before[i] and a.k ~= before[i].k then return a.k, a.name end end
	return nil
end
local function face(fx, fy) Pz.call(p, "setForwardDirection", Vector2.new(fx, fy)) end
local function reset(c)
	Pz.key("ctrl", false)
	L.recover(900)
	L.restoreBody()
	Pz.call(p:getStats(), "set", CharacterStat.PAIN, 0)
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
	setSkills(c.skill or 0)
	setPhys(c.f or 5, c.s or 5)
	Pz.call(p:getStats(), "set", CharacterStat.ENDURANCE, 1.0)
	Pz.call(p:getStats(), "set", CharacterStat.FATIGUE, 0)
	Pz.call(p:getStats(), "set", CharacterStat.PANIC, 0)
	Pz.call(p:getStats(), "set", CharacterStat.STRESS, 0)
end
local function equip(c)
	if not c.item then return end
	local item = instanceItem(c.item)
	p:getInventory():AddItem(item)
	Pz.call(p, "setPrimaryHandItem", item)
	if c.two then Pz.call(p, "setSecondaryHandItem", item) end
end
local function trial(name, c, i)
	reset(c)
	L.settle()
	reset(c)
	face(1, 0)
	Pz.wait(3)
	equip(c)
	if c.endurance then Pz.call(p:getStats(), "set", CharacterStat.ENDURANCE, c.endurance) end
	if c.fatigue then Pz.call(p:getStats(), "set", CharacterStat.FATIGUE, c.fatigue) end
	Pz.wait(2)
	local z = L.zombieAt(p:getX() + 0.7, p:getY(), p:getX(), p:getY(), 3)
	if not z then Pz.log({ ev = "nozombie", tag = name }) return end
	L.engage({ z })
	local before = snap()
	local react, zs, lastR, lastZ = {}, {}, "", nil
	local atkStart, wk, wpart, wAt
	local stateAtReact, animAtReact
	local mood = string.format("end=%s tired=%s", S(Pz.call(p:getMoodles(), "getMoodleLevel", MoodleType.ENDURANCE)), S(Pz.call(p:getMoodles(), "getMoodleLevel", MoodleType.TIRED)))
	local att0
	for u = 1, 400 do
		Pz.wait(1)
		local st = S(Pz.call(z, "getCurrentStateName"))
		if st ~= lastZ then zs[#zs + 1] = L.short(st) .. "@" .. u lastZ = st if st == "AttackState" and not atkStart then atkStart = u end end
		local r = S(Pz.call(p, "getHitReaction"))
		if r ~= lastR then
			react[#react + 1] = (r == "" and "-" or r) .. "@" .. u
			lastR = r
			if r ~= "" and not stateAtReact then stateAtReact = S(Pz.call(p, "getCurrentStateName")) animAtReact = S(Pz.call(p, "getAnimationStateName")) att0 = S(Pz.call(p, "getSurroundingAttackingZombies")) end
		end
		if not wk then
			local k, part = woundNow(before)
			if k then wk, wpart, wAt = k, part, u end
		end
		if atkStart and st ~= "AttackState" and u - atkStart > 80 and u - (wAt or 0) > 5 then
			-- the attack is over; stop 45 updates later so that the stagger shows
			if not Z_END then Z_END = u end
		end
		if Z_END and u - Z_END >= 45 then break end
	end
	Z_END = nil
	Pz.log({ ev = "d2", tag = name, i = i, react = table.concat(react, ","), zs = table.concat(zs, ","), wk = wk, wpart = wpart, wAt = wAt, atk = atkStart, st = stateAtReact, an = animAtReact, att = att0,
		mood = mood, hand = S(Pz.call(p, "getPrimaryHandItem") and p:getPrimaryHandItem():getType() or "none"), melee = Pz.call(p, "getMeleeCombatMod"), wl = Pz.call(p, "getWeaponLevel"),
		fit = Pz.call(p, "getPerkLevel", Perks.Fitness), str = Pz.call(p, "getPerkLevel", Perks.Strength) })
	L.clear({ z })
end
L.world(false)
Pz.set("ZombieLore.ZombiesDragDown", false)
Pz.set("ZombieLore.Strength", 2)
Pz.log({ ev = "d2_start", n = G.n, cells = table.concat(G.cells, ",") })
L.optionNote("d2")
for rep = 1, G.n do
	for _, name in ipairs(G.cells) do trial(name, CELLS[name], rep) end
end
Pz.log({ ev = "d2_end" })
