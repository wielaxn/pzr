-- WPN-PROBE-SHOVE-1 on the stock client (2026-11-22; spec/sim/weapon-melee.md WM3, WM7 e, WM8, WM10, WM11; QUESTIONS "WPN-10"): the shove, the stomp, the knife's close kill and the shove cells of
-- tests/oracle/player/combat_geometry.lua, with the real shove key (a real key press on the hidden display) and a real click, at zombies placed at an EXACT point (the spawn lands at a random point of
-- its square, so the position is set again and read back), tracked (Pz.track), useless and unable to walk; panic and stress held at 0, arm pain and stiffness 0 and the endurance 1.0 before each swing.
-- One "s4_shot" row per swing: the events with their update offsets (hitzombie with the part and the weapon, hitchar with the damage argument, getdamage, addxp, hitxp, zombiedead), the zombie's state
-- changes (update offset from the press: state / animation state / F on the floor / S stagger back / K knocked down), its place along and across the aim line at fixed offsets from the collision moment,
-- its health before, one update after the collision moment and at the end, the endurance around the collision moment, the world sounds near the player, the right foot's injuries before and after,
-- what the hands and the zombie hold afterwards.
-- Blocks (Pz.sh.blocks): shove, shovemulti, stomp, knife, geom, geomfine.  Pz.sh.n is the sample size of the big cells (default 100).
-- Run: as a block of a session suite, see tests/oracle/weapons/README.md ("Round four").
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
local G = Pz.sh or { n = 100, blocks = { "shove", "stomp", "knife", "geom" } }
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR:" .. S(v):sub(1, 100) end
local function f4(v) if type(v) == "number" then return string.format("%.4f", v) end return S(v) end
local function wtype(w) if w == nil then return "nil" end return S(try(function() return w:getType() end)) end

local PERKS = { "Axe", "Blunt", "SmallBlunt", "LongBlade", "SmallBlade", "Spear" }
local function setSkills(level)
	for _, name in ipairs(PERKS) do
		local perk = Perks and Perks[name]
		if perk then pcall(function() p:setPerkLevelDebug(perk, level) end) end
	end
end
local function setStrength(level)
	pcall(function() p:setPerkLevelDebug(Perks.Strength, level) end)
	return Pz.call(p, "getPerkLevel", Perks.Strength)
end

local win = { u0 = nil, ev = {}, hits = {}, snd = {} }
local function mark(name, extra) if win.u0 then win.ev[#win.ev + 1] = name .. "@" .. (Pz.n() - win.u0) .. (extra or "") end end
local startVars
Events.OnWeaponSwing.Add(function(chr, weapon) if chr == p then win.swingAt = Pz.n() win.atSwing = startVars() mark("swing") end end)
local curZs = {}
Events.OnWeaponSwingHitPoint.Add(function(chr, weapon)
	if chr == p then
		win.atHit = startVars() win.hitAt = win.hitAt or Pz.n() mark("hitpoint")
		-- the player's place and facing and the first zombie's place at the collision moment: the cone is tested against these, not against the aim read before the swing
		local g = p:getForwardDirection()
		local z = curZs[1]
		local lv = try(function() return p:getLookVector(Vector2.new()) end)
		local lx, ly = 0, 0
		if type(lv) ~= "string" then lx, ly = lv:getX(), lv:getY() end
		local aa = try(function() return p:getAnimAngle() end)
		local da = try(function() return p:getDirectionAngle() end)
		win.geom = string.format("%.4f,%.4f,%.4f,%.4f,%.4f,%.4f,%.4f,%.4f,%s,%s", p:getX(), p:getY(), g:getX(), g:getY(), z and z:getX() or 0, z and z:getY() or 0, lx, ly, S(type(aa) == "number" and string.format("%.4f", aa) or "nil"), S(type(da) == "number" and string.format("%.4f", da) or "nil"))
	end
end)
Events.OnHitZombie.Add(function(z, attacker, part, weapon) if attacker == p then mark("hitzombie", ":" .. S(part) .. ":" .. wtype(weapon)) end end)
Events.OnPlayerAttackFinished.Add(function(chr, weapon) if chr == p then win.finishedAt = Pz.n() mark("finished", ":" .. wtype(weapon)) end end)
pcall(function() Events.OnWeaponHitCharacter.Add(function(attacker, target, weapon, damage)
	if attacker == p then win.hits[#win.hits + 1] = string.format("%.4f", damage or -1) mark("hitchar", ":" .. f4(damage) .. ":" .. wtype(weapon)) end
end) end)
pcall(function() Events.OnWeaponHitXp.Add(function(chr, weapon, target, damage, count)
	if chr == p then mark("hitxp", ":" .. wtype(weapon) .. ":D=" .. f4(damage) .. ":n=" .. S(count)) end
end) end)
pcall(function() Events.AddXP.Add(function(chr, perk, amount)
	if chr == p then local t = S(perk) if t:find("@") then t = S(try(function() return perk:getId() end)) end mark("addxp", ":" .. t .. ":" .. f4(amount)) end
end) end)
pcall(function() Events.OnPlayerGetDamage.Add(function(chr, kind, damage) mark("getdamage", ":" .. S(kind) .. ":" .. f4(damage) .. ":" .. (chr == p and "player" or "other")) end) end)
pcall(function() Events.OnZombieDead.Add(function(z) mark("zombiedead") end) end)
-- the world sounds within 2.5 tiles of the player (the town's televisions make sounds far away)
pcall(function() Events.OnWorldSound.Add(function(x, y, z, radius, volume, source)
	if win.u0 and math.abs(x - p:getX()) < 2.5 and math.abs(y - p:getY()) < 2.5 then
		win.snd[#win.snd + 1] = string.format("%d:%.2f/%.2f", Pz.n() - win.u0, radius, volume)
	end
end) end)

local FLOATS = { "CombatSpeed", "AttackVariationX", "AttackVariationY" }
local STRINGS = { "Weapon", "AttackType", "ZombieHitReaction" }
local BOOLS = { "AttackAnim", "ShoveAnim", "StompAnim", "CriticalHit", "AimFloorAnim", "AttackFromBehind", "KnifeCritStarted", "isAttacking" }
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

local aimF = { x = 1, y = 0 }
local heldItem = nil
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
	Pz.log({ ev = "s4_aim", fx = aimF.x, fy = aimF.y })
end
local function unaim() Pz.key("ctrl", false) Pz.wait(4) end
local function settle() Pz.tpHold(C.x, C.y, 0, 45) Pz.wait(30) end
local function bareHands() pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end) heldItem = nil Pz.wait(10) end
local function equip(name, both)
	local item = instanceItem(name)
	p:getInventory():AddItem(item)
	Pz.call(p, "setPrimaryHandItem", item)
	Pz.call(p, "setSecondaryHandItem", both and item or nil)
	heldItem = item
	return item
end
local function recover()
	for i = 1, 4 do
		if Pz.call(p, "getCurrentStateName") ~= "PlayerHitReactionState" then return true end
		Pz.wait(30)
		if i == 2 then Pz.call(p, "setHitReaction", "") Pz.call(p, "setVariable", "hitreaction", "") end
		if i == 3 then Pz.tpHold(C.x, C.y, 0, 45) end
	end
	return false
end

-- a zombie `dist` tiles from the player at `ang` degrees from the aim line (positive: toward +y), at that exact point; mode nil standing or "crawler";
-- face "toward" (looks at the player), "away" (back to the player), "side" (looks across)
local function zombieAt(dist, ang, mode, health, face)
	local rad = math.rad(ang or 0)
	local cx, cy = aimF.x * math.cos(rad) - aimF.y * math.sin(rad), aimF.x * math.sin(rad) + aimF.y * math.cos(rad)
	local x, y = p:getX() + dist * cx, p:getY() + dist * cy
	local z = Pz.addZombie(x, y, 0, "Generic01", mode == "crawler")
	if not z then return nil end
	for _, n in ipairs({ "setX", "setLx", "setNextX", "setLastX" }) do Pz.call(z, n, x) end
	for _, n in ipairs({ "setY", "setLy", "setNextY", "setLastY" }) do Pz.call(z, n, y) end
	Pz.call(z, "setCanWalk", false) Pz.call(z, "setUseless", true) Pz.call(z, "setHealth", health or 1.0)
	local fx, fy = -cx, -cy
	if face == "away" then fx, fy = cx, cy elseif face == "side" then fx, fy = -cy, cx end
	Pz.call(z, "setForwardDirection", Vector2.new(fx, fy))
	return z
end
-- a zombie that chases: far from the player (it cannot walk), with the player as its target
local function chaserAt(dist, ang)
	local rad = math.rad(ang or 0)
	local cx, cy = aimF.x * math.cos(rad) - aimF.y * math.sin(rad), aimF.x * math.sin(rad) + aimF.y * math.cos(rad)
	local x, y = p:getX() + dist * cx, p:getY() + dist * cy
	local z = Pz.addZombie(x, y, 0, "Generic01", false)
	if not z then return nil end
	for _, n in ipairs({ "setX", "setLx", "setNextX", "setLastX" }) do Pz.call(z, n, x) end
	for _, n in ipairs({ "setY", "setLy", "setNextY", "setLastY" }) do Pz.call(z, n, y) end
	Pz.call(z, "setCanWalk", false) Pz.call(z, "setHealth", 1000)
	Pz.call(z, "setForwardDirection", Vector2.new(-cx, -cy))
	Pz.call(z, "setTarget", p)
	return z
end
local function whereIs(z)
	local dx, dy = z:getX() - p:getX(), z:getY() - p:getY()
	local along, left = dx * aimF.x + dy * aimF.y, -dx * aimF.y + dy * aimF.x
	return math.sqrt(dx * dx + dy * dy), math.deg(atan2(left, along))
end

-- the right foot's wounds, the left foot's as a control
local FEET = { "Foot_R", "Foot_L" }
local function footRead()
	local out = {}
	for _, name in ipairs(FEET) do
		local bp = try(function() return p:getBodyDamage():getBodyPart(BodyPartType[name]) end)
		if type(bp) ~= "string" then
			local flags = {}
			for _, m in ipairs({ "scratched", "isCut", "bitten", "isDeepWounded", "bleeding", "HasInjury" }) do
				if try(function() return bp[m](bp) end) == true then flags[#flags + 1] = m end
			end
			out[#out + 1] = string.format("%s=pain%.2f,add%.2f,hp%.2f,%s", name, try(function() return bp:getPain() end) or -1, try(function() return bp:getAdditionalPain() end) or -1,
				try(function() return bp:getHealth() end) or -1, table.concat(flags, "+"))
		end
	end
	return table.concat(out, ";")
end
local function footReset()
	pcall(function() for _, name in ipairs({ "Foot_R", "Foot_L", "LowerLeg_R", "LowerLeg_L" }) do
		local bp = p:getBodyDamage():getBodyPart(BodyPartType[name])
		bp:RestoreToFullHealth() bp:setAdditionalPain(0) bp:setStiffness(0)
	end end)
end
local function armReset()
	pcall(function()
		for _, name in ipairs({ "Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R" }) do
			local bp = p:getBodyDamage():getBodyPart(BodyPartType[name])
			bp:setStiffness(0) bp:setAdditionalPain(0)
		end
	end)
end

local function itemTypes(list)
	if type(list) == "string" then return list end
	local t = {}
	for i = 0, list:size() - 1 do t[#t + 1] = S(try(function() return list:get(i):getType() end)) end
	return table.concat(t, "+")
end
local function attachedTypes(z)
	local at = try(function() return z:getAttachedItems() end)
	if type(at) == "string" then return at end
	local t = {}
	for i = 0, (try(function() return at:size() end) or 0) - 1 do
		t[#t + 1] = S(try(function() return at:get(i):getItem():getType() end))
	end
	return table.concat(t, "+")
end
local function stateKey(z)
	local fl = z:isOnFloor() and "F" or "-"
	local sb = try(function() return z:isStaggerBack() end) == true and "S" or "-"
	local kd = try(function() return z:isKnockedDown() end) == true and "K" or "-"
	return S(Pz.call(z, "getCurrentStateName")) .. "/" .. S(Pz.call(z, "getAnimationStateName")) .. "/" .. fl .. sb .. kd
end
local CHECK = { [0] = true, [1] = true, [2] = true, [5] = true, [10] = true, [20] = true, [40] = true, [80] = true }

-- one swing at the zombies `zs` (the first is the watched one); how "click" or "shove"
-- extra: keepAfter (updates watched after the collision moment, default 90), span (updates the whole swing may take, default 240), strength, feet (foot reads), chasers (more zombies, not hit), fields copied into the row
local function shot(tag, how, zs, extra)
	extra = extra or {}
	local chasers = extra.chasers or {}
	Pz.call(p:getStats(), "set", CharacterStat.ENDURANCE, 1.0)
	if heldItem then pcall(function() heldItem:setCondition(heldItem:getConditionMax()) end) end
	Pz.call(p:getStats(), "set", CharacterStat.PANIC, 0)
	Pz.call(p:getStats(), "set", CharacterStat.STRESS, 0)
	armReset()
	if extra.feet then footReset() end
	local strength = extra.strength and setStrength(extra.strength) or nil
	recover()
	local all = {}
	for _, z in ipairs(zs) do all[#all + 1] = z end
	for _, z in ipairs(chasers) do all[#all + 1] = z end
	Pz.track(all)
	Pz.wait(#chasers > 0 and 24 or 6)
	local places = {}
	for i, z in ipairs(zs) do
		local d, a = whereIs(z)
		places[#places + 1] = string.format("%.3f,%.1f,%d", d, a, Pz.call(z, "isOnFloor") and 1 or 0)
	end
	local z1 = zs[1]
	curZs = zs
	local x0, y0 = z1:getX(), z1:getY()
	local h0 = z1:getHealth()
	local hitTime0 = Pz.call(z1, "getHitTime")
	local st0 = stateKey(z1)
	local stats = p:getStats()
	local chase0 = { stats:getNumChasingZombies(), stats:getNumVisibleZombies(), stats:getNumVeryCloseZombies() }
	win = { u0 = Pz.n(), ev = {}, hits = {}, snd = {} }
	local before = startVars()
	local foot0 = extra.feet and footRead() or nil
	local t0 = Pz.n()
	if how == "shove" then Pz.key("space", true) Pz.wait(4) Pz.key("space", false) else Pz.button(true) Pz.wait(4) Pz.button(false) end
	local keepAfter, span = extra.keepAfter or 90, extra.span or 240
	local trans, last, check, endu = {}, st0, {}, {}
	local hAfter, chasePress = nil, nil
	local mdMax, mdZeroAt, ended = -1, nil, nil
	for i = 1, span do
		local now = Pz.n()
		local md = Pz.call(p, "getMeleeDelay")
		if md and md > mdMax then mdMax = md end
		if md and md <= 0 and mdMax > 0 and not mdZeroAt then mdZeroAt = now - t0 end
		if win.finishedAt and not ended then ended = now - t0 end
		local rel = win.hitAt and (now - win.hitAt) or nil
		if not win.swingAt and not chasePress then chasePress = { stats:getNumChasingZombies(), stats:getNumVisibleZombies(), stats:getNumVeryCloseZombies() } end
		if rel and rel >= -1 and rel <= 3 then endu[#endu + 1] = string.format("%d:%.4f", rel, Pz.call(stats, "get", CharacterStat.ENDURANCE) or -1) end
		local key = stateKey(z1)
		if key ~= last then trans[#trans + 1] = (now - t0) .. ":" .. key last = key end
		if rel and CHECK[rel] and not check[rel] then
			local dx, dy = z1:getX() - x0, z1:getY() - y0
			check[rel] = string.format("%d:%.3f:%.3f:%d", rel, dx * aimF.x + dy * aimF.y, -dx * aimF.y + dy * aimF.x, z1:isOnFloor() and 1 or 0)
			if rel == 1 then hAfter = z1:getHealth() end
		end
		if rel and rel >= keepAfter and (mdZeroAt or (ended and now - t0 > ended + 6)) then break end
		Pz.wait(1)
	end
	local cks = {}
	for _, k in ipairs({ 0, 1, 2, 5, 10, 20, 40, 80 }) do if check[k] then cks[#cks + 1] = check[k] end end
	local hf = z1:getHealth()
	local r = { ev = "s4_shot", tag = tag, how = how, places = table.concat(places, ";"), events = table.concat(win.ev, " "), hits = table.concat(win.hits, ","),
		nhit = #win.hits, geom = win.geom, strength = strength, before = before, atSwing = win.atSwing, atHit = win.atHit, pressToSwing = win.swingAt and (win.swingAt - t0) or nil,
		hitRel = win.hitAt and (win.hitAt - t0) or nil, endedAt = ended, mdMax = mdMax, mdZeroAt = mdZeroAt, h0 = h0, hAfter = hAfter, hf = hf, hitTime0 = hitTime0, hitTime1 = Pz.call(z1, "getHitTime"),
		lastPart = S(Pz.call(z1, "getLastHitPart")), st0 = st0, trans = table.concat(trans, " "), checks = table.concat(cks, ";"), endu = table.concat(endu, " "),
		snd = table.concat(win.snd, " "), chase0 = table.concat(chase0, ","), chasePress = chasePress and table.concat(chasePress, ",") or nil, chaseEnd = stats:getNumChasingZombies(),
		endurance = Pz.call(stats, "get", CharacterStat.ENDURANCE), held = wtype(p:getPrimaryHandItem()), held2 = wtype(p:getSecondaryHandItem()),
		dead = z1:isDead() and 1 or 0, zinv = try(function() return itemTypes(z1:getInventory():getItems()) end), zattached = attachedTypes(z1), pstate = S(Pz.call(p, "getCurrentStateName")) }
	if extra.feet then r.foot0, r.foot1 = foot0, footRead() end
	if heldItem then r.cond = try(function() return heldItem:getCondition() end) r.invHas = try(function() return p:getInventory():contains(heldItem) end) end
	for k, v in pairs(extra) do if k ~= "chasers" and k ~= "feet" and k ~= "keepAfter" and k ~= "span" and k ~= "strength" then r[k] = v end end
	Pz.log(r)
	win = { u0 = nil, ev = {}, hits = {}, snd = {} }
	for _, z in ipairs(all) do M.removeZombie(z) end
	Pz.track({})
	Pz.wait(8)
end

-- ===== shove: the bat in both hands and the hands empty, Strength 0, 5 and 10, a standing zombie 0.8 ahead facing the player, across and away
local FACES = { "toward", "side", "away" }
local function shoveBlock(n)
	local n2 = math.max(3, math.floor(n * 0.4))
	setSkills(0)
	for _, grip in ipairs({ "bare", "bat" }) do
		settle()
		if grip == "bat" then equip("Base.BaseballBat", true) else bareHands() end
		aim_east() unaim()
		for _, str in ipairs({ 0, 5, 10 }) do
			for _, face in ipairs(FACES) do
				local count = face == "toward" and n or n2
				for rep = 1, count do
					local z = zombieAt(0.8, 0, nil, 1.0, face)
					if z then shot("shove." .. grip, "shove", { z }, { strength = str, grip = grip, face = face, rep = rep, dist = 0.8, ang = 0 }) end
				end
			end
		end
	end
	setStrength(5)
end

-- shovemulti: three zombies in the cone (0.8 ahead, 0.9 at 15 degrees to each side), hands empty and the bat in the hands, the sandbox option MultiHitZombies on and off
local function multiHit(on)
	pcall(function() getSandboxOptions():set("MultiHitZombies", on) end)
	local v = try(function() return getSandboxOptions():getOptionByName("MultiHitZombies"):getValue() end)
	Pz.log({ ev = "s4_option", name = "MultiHitZombies", asked = on, value = S(v) })
end
local function shoveMultiBlock(n)
	setSkills(0) setStrength(5)
	for _, on in ipairs({ false, true }) do
		multiHit(on)
		for _, grip in ipairs({ "bare", "bat" }) do
			settle()
			if grip == "bat" then equip("Base.BaseballBat", true) else bareHands() end
			aim_east() unaim()
			for rep = 1, n do
				local a, b, c = zombieAt(0.8, 0, nil, 1.0, "toward"), zombieAt(0.9, 15, nil, 1.0, "toward"), zombieAt(0.9, -15, nil, 1.0, "toward")
				if a and b and c then shot("shovemulti." .. grip, "shove", { a, b, c }, { keepAfter = 40, grip = grip, rep = rep, multi = on }) end
			end
		end
	end
	multiHit(false)
end

-- ===== stomp: a crawler 0.5 ahead, Strength 0, 5 and 10, shod (Shoes_Black) and barefoot; the stomper's right foot read before and after
local function wornFeet()
	local out = {}
	pcall(function()
		local worn = p:getWornItems()
		for i = 0, worn:size() - 1 do
			local it = worn:get(i)
			out[#out + 1] = S(try(function() return it:getLocation() end)) .. "=" .. S(try(function() return it:getItem():getType() end))
		end
	end)
	return table.concat(out, ",")
end
local function stripShoes()
	pcall(function()
		local worn = p:getWornItems()
		local drop = {}
		for i = 0, worn:size() - 1 do
			local item = worn:get(i):getItem()
			local loc = S(try(function() return worn:get(i):getLocation() end))
			if loc:lower():find("shoe") or loc:lower():find("sock") or loc:lower():find("foot") then drop[#drop + 1] = item end
		end
		for _, item in ipairs(drop) do p:removeWornItem(item) end
	end)
end
local function wearShoes()
	local sh = instanceItem("Base.Shoes_Black")
	p:getInventory():AddItem(sh)
	local ok, err = pcall(function() p:setWornItem(sh:getBodyLocation(), sh) end)
	Pz.log({ ev = "s4_shoes", ok = S(ok), err = ok and "" or S(err):sub(1, 120), worn = wornFeet(), stomp = S(try(function() return sh:getStompPower() end)), lower = S(try(function() return sh:getConditionLowerChance() end)) })
	return sh
end
local function stompBlock(n)
	Pz.noGod = true
	pcall(function() p:setGodMod(false) end)
	setSkills(0)
	settle() bareHands() aim_east() unaim()
	Pz.log({ ev = "s4_worn", worn = wornFeet() })
	for _, shoes in ipairs({ "shod", "bare" }) do
		stripShoes()
		local sh = nil
		if shoes == "shod" then sh = wearShoes() end
		Pz.wait(20)
		Pz.log({ ev = "s4_worn", state = shoes, worn = wornFeet() })
		heldItem = nil
		for _, str in ipairs({ 0, 5, 10 }) do
			for rep = 1, n do
				if sh then pcall(function() sh:setCondition(sh:getConditionMax()) end) end
				local z = zombieAt(0.5, 0, "crawler", 1.0, "toward")
				if z then shot("stomp." .. shoes, "shove", { z }, { strength = str, feet = true, keepAfter = 20, shoes = shoes, rep = rep, dist = 0.5,
					shoeCond = sh and try(function() return sh:getCondition() end) or nil }) end
				if sh then Pz.log({ ev = "s4_shoecond", tag = "stomp." .. shoes, rep = rep, cond = S(try(function() return sh:getCondition() end)) }) end
			end
		end
	end
	stripShoes()
	Pz.noGod = false
	pcall(function() p:setGodMod(true) end)
	setStrength(5)
end

-- stompreach: a crawler at 0.3 to 1.4 tiles, lying toward the player, away from it and across, Strength 5, shod: when the shove key is a stomp, which bone it touches, its damage number
local function stompReachBlock(n)
	setSkills(0)
	settle() bareHands() aim_east() unaim()
	stripShoes()
	local sh = wearShoes()
	Pz.wait(20)
	for _, d in ipairs({ 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.4 }) do
		for _, face in ipairs({ "toward", "away", "side" }) do
			for rep = 1, n do
				pcall(function() sh:setCondition(sh:getConditionMax()) end)
				local z = zombieAt(d, 0, "crawler", 1.0, face)
				if z then shot("stompreach", "shove", { z }, { strength = 5, keepAfter = 20, face = face, dist = d, rep = rep }) end
			end
		end
	end
	stripShoes()
	setStrength(5)
end

-- stompedge: the edges the stompreach block bracketed: toward 0.5 to 0.6 (spine to legs) and 1.1 to 1.2 (the end), away 1.0 to 1.1, across 0.5 to 0.6
local function stompEdgeBlock(n)
	setSkills(0)
	settle() bareHands() aim_east() unaim()
	stripShoes()
	local sh = wearShoes()
	Pz.wait(20)
	local lists = { toward = { 0.52, 0.54, 0.56, 0.58, 1.12, 1.14, 1.16, 1.18 }, away = { 1.02, 1.04, 1.06, 1.08 }, side = { 0.52, 0.54, 0.56, 0.58 } }
	for _, face in ipairs({ "toward", "away", "side" }) do
		for _, d in ipairs(lists[face]) do
			for rep = 1, n do
				pcall(function() sh:setCondition(sh:getConditionMax()) end)
				local z = zombieAt(d, 0, "crawler", 1.0, face)
				if z then shot("stompreach", "shove", { z }, { strength = 5, keepAfter = 20, face = face, dist = d, rep = rep }) end
			end
		end
	end
	stripShoes()
	setStrength(5)
end

-- ===== knife: a kitchen knife (condition kept at the maximum), Small Blade 0, a click at a zombie 0.4 ahead that looks away or at the player, with no target, with 0, 1 and 2 chasers
local function ensureKnife()
	local held = p:getPrimaryHandItem()
	if held == nil or wtype(held) ~= "KitchenKnife" then equip("Base.KitchenKnife", false) end
end
local function knifeBlock(n)
	setSkills(0) setStrength(5)
	for _, chasers in ipairs({ 0, 1, 2 }) do
		for _, face in ipairs({ "away", "toward" }) do
			settle() equip("Base.KitchenKnife", false) aim_east()
			local count = chasers == 0 and n * 3 or n
			for rep = 1, count do
				ensureKnife()
				local z = zombieAt(0.4, 0, nil, 1.0, face)
				local ch = {}
				for k = 1, chasers do local c = chaserAt(4 + k, (k == 1) and 25 or -25) if c then ch[#ch + 1] = c end end
				if z then shot("knife.close", "click", { z }, { chasers = ch, keepAfter = 40, face = face, nchasers = chasers, rep = rep, dist = 0.4 }) end
			end
			unaim()
		end
	end
end

-- ===== geom: the 9 x 9 cells of combat_geometry.lua with the real shove key (hands empty), then the fine edges with the hands empty and the bat in the hands
local GDIST = G.gdist or { 0.4, 0.8, 1.0, 1.2, 1.3, 1.5, 1.8, 2.0, 2.5 }
local GDEG = G.gdeg or { 0, 20, 40, 41.4, 60, 80, 100, 120, 180 }
local function geomBlock(n)
	setSkills(0) setStrength(5)
	settle() bareHands() aim_east() unaim()
	for _, d in ipairs(GDIST) do
		for _, a in ipairs(GDEG) do
			for rep = 1, n do
				local z = zombieAt(d, a, nil, 1.0, "toward")
				if z then shot("geom.grid", "shove", { z }, { keepAfter = 14, dist = d, ang = a, rep = rep, grip = "bare" }) end
			end
		end
	end
end
local function geomFineBlock(n)
	setSkills(0) setStrength(5)
	for _, grip in ipairs({ "bare", "bat" }) do
		settle()
		if grip == "bat" then equip("Base.BaseballBat", true) else bareHands() end
		aim_east() unaim()
		for _, side in ipairs({ 1, -1 }) do
			for _, d in ipairs({ 0.6, 0.9, 1.1, 1.3 }) do
				for _, a in ipairs({ 40, 45, 50, 55, 57, 59, 61, 63, 65, 70 }) do
					for rep = 1, n do
						local z = zombieAt(d, a * side, nil, 1.0, "toward")
						if z then shot("geom.edge", "shove", { z }, { keepAfter = 14, dist = d, ang = a * side, rep = rep, grip = grip }) end
					end
				end
			end
			for _, a in ipairs({ 0, 30 }) do
				for _, d in ipairs({ 1.0, 1.1, 1.2, 1.3, 1.32, 1.34, 1.36, 1.38, 1.4, 1.45, 1.5, 1.6 }) do
					for rep = 1, n do
						local z = zombieAt(d, a * side, nil, 1.0, "toward")
						if z then shot("geom.reach", "shove", { z }, { keepAfter = 14, dist = d, ang = a * side, rep = rep, grip = grip }) end
					end
				end
			end
		end
	end
end

-- geomlook: the cone's two edges at 0.9 and 1.2 tiles with the player's look vector, animation angle and direction angle read at the collision moment (the fine block found the edge at 60 degrees on one side and about 64 on the other)
local function geomLookBlock(n)
	setSkills(0) setStrength(5)
	settle() bareHands() aim_east() unaim()
	for _, d in ipairs({ 0.9, 1.2 }) do
		for _, a in ipairs({ -68, -66, -64, -62, -60, -58, -56, 56, 58, 60, 62, 64, 66 }) do
			for rep = 1, n do
				local z = zombieAt(d, a, nil, 1.0, "toward")
				if z then shot("geom.look", "shove", { z }, { keepAfter = 14, dist = d, ang = a, rep = rep, grip = "bare" }) end
			end
		end
	end
end

local function runBlock(b)
	Pz.log({ ev = "s4_block", name = b, n = G.n })
	if b == "shove" then shoveBlock(G.n)
	elseif b == "shovemulti" then shoveMultiBlock(G.multiN or 10)
	elseif b == "stomp" then stompBlock(G.n)
	elseif b == "stompreach" then stompReachBlock(G.reachN or 6)
	elseif b == "stompedge" then stompEdgeBlock(G.edgeN or 6)
	elseif b == "knife" then knifeBlock(G.knifeN or 100)
	elseif b == "geom" then geomBlock(G.gridN or 2)
	elseif b == "geomfine" then geomFineBlock(G.fineN or 2)
	elseif b == "geomlook" then geomLookBlock(G.lookN or 3)
	end
end
for _, b in ipairs(G.blocks) do runBlock(b) end
Pz.key("ctrl", false)
if not Pz.suite then Pz.done() end
