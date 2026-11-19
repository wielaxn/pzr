-- WPN-PROBE-MELEE-1 and MELEE-2 on the stock client (spec/sim/weapon-melee.md WM1 to WM12; ledger weapon.melee.*; QUESTIONS weapon.melee.runs.001, weapon.item.perkmod.001):
-- real swings (the aim key and a real mouse click; the shove with the shove key) at zombies placed at an EXACT point (the spawn call lands at a random point of its
-- square, so the position is set again and read back). One "m1_swing" line per swing: the weapon, the level, the zombie's real distance and angle from the aim line, the
-- events with their updates (OnWeaponSwing, OnWeaponSwingHitPoint, OnHitZombie with the part, OnWeaponHitCharacter with the damage and the hit order, OnPlayerAttackFinished),
-- the variables at the swing and at the collision moment (AttackType, CriticalHit, ShoveAnim, StompAnim, AimFloorAnim), the zombie's health lost, the melee delay's
-- largest value and the update it reached zero. Blocks (Pz.m1.blocks): dmg (damage per weapon and skill level), hitidx (three zombies in a row: the damage of the first,
-- second and third hit), ring (distance and angle: the reach, the cone and the shove share), pain (arm pain), kind (the attack kind shares), floor (a crawler and a
-- zombie knocked down on the floor: the floor node and the stomp), delays (the melee delay of a shove, a stomp and a knife critical).
-- Run: as a block of a session suite, see tests/oracle/weapons/README.md ("Round two"); the blocks are chosen by Pz.g2.blocks / Pz.m1.blocks / the DP_* globals.
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
Pz.call(p, "setGodMod", true)
Pz.spawn(function()      -- panic and stress cut the damage roll and zombies at the feet raise them: both are held at 0 at every update
	while true do
		Pz.call(p:getStats(), "set", CharacterStat.PANIC, 0)
		Pz.call(p:getStats(), "set", CharacterStat.STRESS, 0)
		Pz.wait(1)
	end
end)
local G = Pz.m1 or { n = 16, blocks = { "ring", "dmg", "hitidx", "pain", "kind", "floor", "delays" } }
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR:" .. S(v):sub(1, 100) end

local PERKS = { "Axe", "Blunt", "SmallBlunt", "LongBlade", "SmallBlade", "Spear" }
local function setSkills(level)
	for _, name in ipairs(PERKS) do
		local perk = Perks and Perks[name]
		if perk then pcall(function() p:setPerkLevelDebug(perk, level) end) end
	end
	local out = {}
	for _, name in ipairs(PERKS) do local perk = Perks and Perks[name] out[#out + 1] = name .. "=" .. S(perk and Pz.call(p, "getPerkLevel", perk)) end
	Pz.log({ ev = "m1_skills", asked = level, levels = table.concat(out, ",") })
end

local win = { u0 = nil, ev = {}, hits = {} }
local function mark(name, extra) if win.u0 then win.ev[#win.ev + 1] = name .. "@" .. (Pz.n() - win.u0) .. (extra or "") end end
local startVars
Events.OnWeaponSwing.Add(function(chr, weapon) if chr == p then win.swingAt = Pz.n() win.atSwing = startVars() mark("swing") end end)
Events.OnWeaponSwingHitPoint.Add(function(chr, weapon) if chr == p then win.atHit = startVars() win.hitAt = win.hitAt or Pz.n() mark("hitpoint") end end)
Events.OnHitZombie.Add(function(z, attacker, part, weapon) if attacker == p then mark("hitzombie", ":" .. S(part)) end end)
Events.OnPlayerAttackFinished.Add(function(chr, weapon) if chr == p then win.finishedAt = Pz.n() mark("finished") end end)
pcall(function() Events.OnWeaponHitCharacter.Add(function(attacker, target, weapon, damage)
	if attacker == p then win.hits[#win.hits + 1] = string.format("%.4f", damage or -1) mark("hitchar", ":" .. S(damage)) end
end) end)

local FLOATS = { "CombatSpeed", "AttackVariationX", "AttackVariationY" }
local STRINGS = { "Weapon", "AttackType", "ZombieHitReaction" }
local BOOLS = { "AttackAnim", "ShoveAnim", "StompAnim", "CriticalHit", "AimFloorAnim", "AttackFromBehind", "BlockMovement", "isAttacking" }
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

local armPain = 0
local aimF = { x = 1, y = 0 }
local function atan2(y, x)
	if math.atan2 then return math.atan2(y, x) end
	if x > 0 then return math.atan(y / x) end
	if x < 0 then return math.atan(y / x) + (y >= 0 and math.pi or -math.pi) end
	return y >= 0 and math.pi / 2 or -math.pi / 2
end
local function aim_east()
	Pz.mouse(900, 360)
	Pz.key("ctrl", true)
	Pz.wait(20)
	-- the body turns to the pointer slowly: wait until the facing has stood still for 12 updates (at most 240)
	local lx, ly, still = nil, nil, 0
	for i = 1, 240 do
		local g = p:getForwardDirection()
		local x, y = g:getX(), g:getY()
		if lx and math.abs(x - lx) + math.abs(y - ly) < 0.0005 then still = still + 1 else still = 0 end
		lx, ly = x, y
		if still >= 12 then break end
		Pz.wait(1)
	end
	local f = p:getForwardDirection()
	aimF = { x = f:getX(), y = f:getY() }
	Pz.log({ ev = "m1_aim", fx = aimF.x, fy = aimF.y })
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
local function recover(tag)
	for i = 1, 4 do
		if Pz.call(p, "getCurrentStateName") ~= "PlayerHitReactionState" then return true end
		Pz.wait(30)
		if i == 2 then Pz.call(p, "setHitReaction", "") Pz.call(p, "setVariable", "hitreaction", "") end
		if i == 3 then Pz.tpHold(C.x, C.y, 0, 45) end
	end
	return false
end

-- a zombie `dist` tiles from the player at `ang` degrees to the left of the aim line, at that exact point; `mode` nil standing, "crawler", "floor"
local function zombieAt(dist, ang, mode)
	local rad = math.rad(ang or 0)
	local cx, cy = aimF.x * math.cos(rad) - aimF.y * math.sin(rad), aimF.x * math.sin(rad) + aimF.y * math.cos(rad)
	local x, y = p:getX() + dist * cx, p:getY() + dist * cy
	local z = Pz.addZombie(x, y, 0, "Generic01", mode == "crawler")
	if not z then return nil end
	for _, n in ipairs({ "setX", "setLx", "setNextX", "setLastX" }) do Pz.call(z, n, x) end
	for _, n in ipairs({ "setY", "setLy", "setNextY", "setLastY" }) do Pz.call(z, n, y) end
	Pz.call(z, "setCanWalk", false) Pz.call(z, "setUseless", true) Pz.call(z, "setHealth", 1000)
	Pz.call(z, "setForwardDirection", Vector2.new(-cx, -cy))
	if mode == "floor" then Pz.call(z, "setOnFloor", true) Pz.call(z, "setKnockedDown", true) end
	return z
end
local function whereIs(z)
	local dx, dy = z:getX() - p:getX(), z:getY() - p:getY()
	local along, left = dx * aimF.x + dy * aimF.y, -dx * aimF.y + dy * aimF.x
	return math.sqrt(dx * dx + dy * dy), math.deg(atan2(left, along))
end

-- one swing at the zombies `zs` (their real places are read after they stood a few updates): how "click" or "shove"; `span` updates logged at most
local function swing(tag, how, zs, span, extra)
	Pz.call(p:getStats(), "set", CharacterStat.ENDURANCE, 1.0)
	-- the swings of a long run raise panic and stress (zombies at the feet, hits): they cut the damage roll (a first full run showed every weapon at the same two clamped values), so they are set to 0 before each swing
	Pz.call(p:getStats(), "set", CharacterStat.PANIC, 0)
	Pz.call(p:getStats(), "set", CharacterStat.STRESS, 0)
	-- the arms' pain also grows over a run (the muscle strain of swinging; the first full session read 16 on the right hand with the additional pain at 0, and the damage roll divides by it): stiffness and additional pain are set before each swing, the pain read after the settle updates below
	pcall(function()
		for _, name in ipairs({ "Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R" }) do
			local bp = p:getBodyDamage():getBodyPart(BodyPartType[name])
			bp:setStiffness(0) bp:setAdditionalPain(armPain)
		end
	end)
	recover(tag)
	Pz.track(zs)
	Pz.wait(6)
	local places = {}
	for i, z in ipairs(zs) do
		local d, a = whereIs(z)
		places[#places + 1] = string.format("%.3f,%.1f,%d", d, a, Pz.call(z, "isOnFloor") and 1 or 0)
	end
	local h0 = {}
	for i, z in ipairs(zs) do h0[i] = z:getHealth() end
	win = { u0 = Pz.n(), ev = {}, hits = {} }
	local before = startVars()
	local mdStart = Pz.call(p, "getMeleeDelay")
	local pain0 = nil
	pcall(function() pain0 = p:getBodyDamage():getBodyPart(BodyPartType.Hand_R):getPain() end)
	local t0 = Pz.n()
	if how == "shove" then Pz.key("space", true) Pz.wait(4) Pz.key("space", false) else Pz.button(true) Pz.wait(4) Pz.button(false) end
	local mdMax, mdMaxAt, mdZeroAt, removed = -1, nil, nil, false
	local ended = nil
	for i = 1, span do
		local md = Pz.call(p, "getMeleeDelay")
		if md and md > mdMax then mdMax, mdMaxAt = md, Pz.n() - t0 end
		if md and md <= 0 and mdMaxAt and mdMax > 0 and not mdZeroAt then mdZeroAt = Pz.n() - t0 end
		if not removed and ((win.hitAt and Pz.n() - win.hitAt >= 4) or i > 70) then
			for _, z in ipairs(zs) do M.removeZombie(z) end
			Pz.track({}) removed = true
		end
		if win.finishedAt and not ended then ended = Pz.n() - t0 end
		if ended and (mdZeroAt or (mdMax <= 0 and Pz.n() - t0 > ended + 6)) and removed then break end
		Pz.wait(1)
	end
	local lost = {}
	for i, z in ipairs(zs) do lost[i] = string.format("%.4f", h0[i] - z:getHealth()) end
	local r = { ev = "m1_swing", tag = tag, how = how, places = table.concat(places, ";"), events = table.concat(win.ev, " "), hits = table.concat(win.hits, ","),
		lost = table.concat(lost, ","), before = before, atSwing = win.atSwing, atHit = win.atHit, pressToSwing = win.swingAt and (win.swingAt - t0) or nil,
		hitAfter = (win.hitAt and win.swingAt) and (win.hitAt - win.swingAt) or nil, endedAt = ended, mdStart = mdStart, mdMax = mdMax, mdMaxAt = mdMaxAt, mdZeroAt = mdZeroAt,
		pain0 = pain0, health = Pz.call(p:getBodyDamage(), "getHealth"), panic = Pz.call(p:getStats(), "get", CharacterStat.PANIC), stress = Pz.call(p:getStats(), "get", CharacterStat.STRESS),
		endurance = Pz.call(p:getStats(), "get", CharacterStat.ENDURANCE) }
	for k, v in pairs(extra or {}) do r[k] = v end
	Pz.log(r)
	win = { u0 = nil, ev = {}, hits = {} }
	if not removed then for _, z in ipairs(zs) do M.removeZombie(z) end Pz.track({}) end
	Pz.wait(8)
end

-- dmg: each weapon at the skill levels, a standing zombie at 0.9 in front
-- the distance is each weapon's own (a click at a zombie closer than the weapon's reach is turned into a shove: the ringw block finds that edge; the first session's sledgehammer and spear shoved at 0.9)
local DMG = {
	{ "bat_both", "Base.BaseballBat", true, { 0, 3, 5, 7, 10 }, 1.1 },
	{ "axe_both", "Base.Axe", true, { 0, 3, 7, 10 }, 1.1 },
	{ "knife", "Base.KitchenKnife", false, { 0, 5, 10 }, 0.9 },
	{ "machete", "Base.Machete", false, { 0, 10 }, 1.1 },
	{ "sledge_both", "Base.Sledgehammer", true, { 0, 10 }, G.sledgeDist or 1.3 },
	{ "hammer", "Base.Hammer", false, { 0, 10 }, 1.0 },
	{ "spear_both", "Base.SpearCrafted", true, { 0, 10 }, G.spearDist or 1.3 },
}
local function dmgBlock(n)
	for _, w in ipairs(DMG) do
		for _, level in ipairs(w[4]) do
			settle() setSkills(level) equip(w[2], w[3]) aim_east()
			for rep = 1, n do
				local z = zombieAt(w[5], 0)
				if z then swing("dmg." .. w[1] .. ".L" .. level, "click", { z }, 150, { weapon = w[1], level = level, rep = rep }) end
			end
			unaim()
		end
	end
end

-- hitidx: three zombies a swing can reach (1.1 ahead, and 1.33 at 20 degrees to each side: zombies closer together push one another apart), bat in both hands: the damage of the first, second and third hit
local function hitidxBlock(n)
	settle() setSkills(5) equip("Base.BaseballBat", true) aim_east()
	for rep = 1, n do
		local a, b, c = zombieAt(1.1, 0), zombieAt(1.33, 20), zombieAt(1.33, -20)
		if a and b and c then swing("hitidx.bat_both", "click", { a, b, c }, 150, { weapon = "bat_both", level = 5, rep = rep }) end
	end
	settle() setSkills(5) equip("Base.Axe", true) aim_east()
	for rep = 1, n do
		local a, b, c = zombieAt(1.1, 0), zombieAt(1.33, 20), zombieAt(1.33, -20)
		if a and b and c then swing("hitidx.axe_both", "click", { a, b, c }, 150, { weapon = "axe_both", level = 5, rep = rep }) end
	end
	unaim()
end

-- ring: a bat in both hands, one zombie at a distance and angle; and the shove key at the same points
local DIST = G.dist or { 0.4, 0.6, 0.8, 1.0, 1.2, 1.4, 1.6, 1.8, 2.0, 2.4 }
local ANG = G.ang or { 0, 20, 40, 60, 80, 100, 130, 170 }
local function ringBlock(n)
	settle() setSkills(5) equip("Base.BaseballBat", true) aim_east()
	for _, d in ipairs(DIST) do
		for _, a in ipairs(ANG) do
			for rep = 1, n do
				local z = zombieAt(d, a)
				if z then swing("ring.bat", "click", { z }, 130, { weapon = "bat_both", dist = d, ang = a, rep = rep }) end
			end
		end
	end
	unaim()
	-- bare-handed shove key
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
	Pz.wait(10)
	for _, d in ipairs(G.sdist or { 0.4, 0.7, 1.0, 1.3, 1.6 }) do
		for _, a in ipairs(G.sang or { 0, 40, 80 }) do
			for rep = 1, n do
				local z = zombieAt(d, a)
				if z then swing("ring.shove", "shove", { z }, 100, { weapon = "bare", dist = d, ang = a, rep = rep }) end
			end
		end
	end
end

-- pain: the arm pain of the right hand and forearm (additional pain), bat in both hands
local function painBlock(n)
	settle() setSkills(5) equip("Base.BaseballBat", true) aim_east()
	for _, pain in ipairs({ 0, 20, 40, 80 }) do
		armPain = pain
		for rep = 1, n do
			local z = zombieAt(1.1, 0)
			if z then swing("pain.bat_both.P" .. pain, "click", { z }, 150, { weapon = "bat_both", level = 5, pain = pain, rep = rep }) end
		end
	end
	armPain = 0
	unaim()
end

-- kind: the attack-kind shares from the variable AttackType, a zombie at 0.9, skill 5
local KIND = {
	{ "2handed_bat", "Base.BaseballBat", true },
	{ "1handed_hammer", "Base.Hammer", false },
	{ "knife", "Base.KitchenKnife", false, 0.9 },
	{ "heavy_sledge", "Base.Sledgehammer", true, 1.3 },
	{ "spear", "Base.SpearCrafted", true, 1.3 },
}
local function kindBlock(n)
	for _, w in ipairs(KIND) do
		settle() setSkills(5) equip(w[2], w[3]) aim_east()
		local count = (w[1] == "heavy_sledge" or w[1] == "spear") and math.floor(n / 2) or n
		for rep = 1, count do
			local z = zombieAt(w[4] or 0.9, 0)
			if z then swing("kind." .. w[1], "click", { z }, 150, { weapon = w[1], level = 5, rep = rep }) end
		end
		unaim()
	end
end

-- floor: a crawler (the game's own lying zombie) and a zombie set on the floor, at 0.7 and 1.2: the click (the floor node?) and the shove key (the stomp)
local function floorBlock(n)
	for _, w in ipairs({ { "bat_both", "Base.BaseballBat", true }, { "knife", "Base.KitchenKnife", false } }) do
		settle() setSkills(5) equip(w[2], w[3]) aim_east()
		for _, mode in ipairs({ "crawler", "floor" }) do
			for _, d in ipairs({ 0.7, 1.2 }) do
				for rep = 1, n do
					local z = zombieAt(d, 0, mode)
					if z then swing("floor.click." .. mode, "click", { z }, 130, { weapon = w[1], mode = mode, dist = d, rep = rep }) end
				end
			end
		end
		unaim()
	end
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
	for _, mode in ipairs({ "crawler", "floor" }) do
		for _, d in ipairs({ 0.5, 0.8 }) do
			for rep = 1, n do
				local z = zombieAt(d, 0, mode)
				if z then swing("floor.stomp." .. mode, "shove", { z }, 100, { weapon = "bare", mode = mode, dist = d, rep = rep }) end
			end
		end
	end
end

-- delays: the melee delay after a shove (bare hands, a standing zombie at 0.6), a stomp (bare, crawler at 0.5) and each weapon's swing (a standing zombie at 0.9)
local function delaysBlock(n)
	settle() setSkills(5) pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
	aim_east() unaim()
	for rep = 1, n do local z = zombieAt(0.6, 0) if z then swing("delay.shove_bare", "shove", { z }, 100, { weapon = "bare", rep = rep }) end end
	for rep = 1, n do local z = zombieAt(0.5, 0, "crawler") if z then swing("delay.stomp_crawler", "shove", { z }, 100, { weapon = "bare", rep = rep }) end end
	equip("Base.BaseballBat", true) aim_east() unaim()
	for rep = 1, n do local z = zombieAt(0.6, 0) if z then swing("delay.shove_bat", "shove", { z }, 100, { weapon = "bat_both", rep = rep }) end end
	for _, w in ipairs({ { "knife", "Base.KitchenKnife", false }, { "hammer", "Base.Hammer", false }, { "axe_both", "Base.Axe", true }, { "machete", "Base.Machete", false } }) do
		settle() setSkills(5) equip(w[2], w[3]) aim_east()
		for rep = 1, n do local z = zombieAt(0.9, 0) if z then swing("delay.swing." .. w[1], "click", { z }, 150, { weapon = w[1], rep = rep }) end end
		unaim()
	end
end

-- ringw: each melee weapon alone (skill 5): a zombie straight ahead at 0.5 to 2.2 tiles, 2 clicks per distance: where the click turns into a shove, where the swing hits and where it ends
local RW = {
	{ "knife", "Base.KitchenKnife", false }, { "hammer", "Base.Hammer", false }, { "axe_both", "Base.Axe", true }, { "machete", "Base.Machete", false },
	{ "sledge_both", "Base.Sledgehammer", true }, { "spear_both", "Base.SpearCrafted", true },
}
local function ringwBlock(n)
	for _, w in ipairs(RW) do
		settle() setSkills(5) equip(w[2], w[3]) aim_east()
		for _, d in ipairs({ 0.5, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.8, 2.0, 2.2 }) do
			for rep = 1, n do
				local z = zombieAt(d, 0)
				if z then swing("ringw." .. w[1], "click", { z }, 130, { weapon = w[1], dist = d, ang = 0, rep = rep }) end
			end
		end
		unaim()
	end
end

local function runBlock(b)
	Pz.log({ ev = "m1_block", name = b, n = G.n })
	if b == "dmg" then dmgBlock(G.n)
	elseif b == "hitidx" then hitidxBlock(G.n)
	elseif b == "ring" then ringBlock(G.ringN or 1)
	elseif b == "ringw" then ringwBlock(2)
	elseif b == "pain" then painBlock(G.n)
	elseif b == "kind" then kindBlock(G.kindN or G.n)
	elseif b == "floor" then floorBlock(math.max(3, math.floor(G.n / 4)))
	elseif b == "delays" then delaysBlock(math.max(4, math.floor(G.n / 2)))
	end
end
for _, b in ipairs(G.blocks) do runBlock(b) end
Pz.key("ctrl", false)
if not Pz.suite then Pz.done() end
