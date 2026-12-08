-- DANGER-PROBE-1 part II (stock client started with -debug, solo world; the player is NOT in god mode): the live landing of a real zombie's attack.
-- Pz.d1 = { blocks = {...}, n = trials per side, reps = windows per attackers cell }. Blocks (this file's order):
--   dirs   8 directions (0, 45, ..., 315 degrees round the player who faces +x), `dn` trials each: the side test, the reaction text, the part, the kind
--   sides  front (0), behind (180), left (90), right (270): n trials each, one zombie 0.7 tiles away, the player naked with empty hands, one attacker
--   sleep  the player asleep when the zombie bites (does the landing wake it)
--   multi  the attackers count: windows in which 1, 2 or 3 real zombies stand behind the player in the attack state (ZombiesDragDown false): at the first update
--          that getSurroundingAttackingZombies reads the number, 1,000 direct calls of the body-attack call (the part drawn by the engine), body restored between
-- Rows ("ev" field): land (one per wound: dir, deg, side test text, reaction text, kind, part, parthealth, overall at the landing update and later, pain at the landing and
-- 1, 2, 5, 10 updates later, facing, the zombie's place), miss (an attack that ended with no wound), multi (one per window), mser (the series of one window), trial_end.
local L = Pz.lib("crowd_lib.lua")
local M, p, C = L.M, L.p, L.C
local G = Pz.d1 or { blocks = { "dirs", "sides", "sleep", "multi" }, n = 120, dn = 8, reps = 3 }
local function has(b) for _, x in ipairs(G.blocks) do if x == b then return true end end return false end
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function pain() return Pz.call(p:getStats(), "get", CharacterStat.PAIN) end
local function setPain(v) Pz.call(p:getStats(), "set", CharacterStat.PAIN, v) end
local bd = p:getBodyDamage()
local function partList()
	local parts = Pz.call(bd, "getBodyParts")
	local out = {}
	if parts then for i = 0, parts:size() - 1 do out[#out + 1] = parts:get(i) end end
	return out
end
local KINDS = { { "bitten", "b" }, { "isCut", "c" }, { "scratched", "s" }, { "isDeepWounded", "d" } }
local function snap()
	local out = {}
	for i, bp in ipairs(partList()) do
		local k = ""
		for _, kk in ipairs(KINDS) do if Pz.call(bp, kk[1]) then k = k .. kk[2] end end
		out[i] = { k = k, h = Pz.call(bp, "getHealth") or 100, name = S(Pz.call(bp, "getType")) }
	end
	return out
end
local function changed(before)
	local after = snap()
	for i, a in ipairs(after) do
		local b = before[i]
		if b and a.k ~= b.k then return i, a, b end
	end
	return nil
end
local function facing()
	local f = Pz.call(p, "getForwardDirection")
	if f then return string.format("%.3f,%.3f", f:getX(), f:getY()) end
	return "nil"
end
local function face(fx, fy) Pz.call(p, "setForwardDirection", Vector2.new(fx, fy)) end
local function reset()
	Pz.key("ctrl", false)
	L.recover(900)
	L.restoreBody()
	setPain(0)
	Pz.call(p, "setAsleep", false)
end
local function overall() return Pz.call(bd, "getOverallBodyHealth") end
local function placeAt(deg, dist)
	local a = math.rad(deg)
	return L.zombieAt(p:getX() + dist * math.cos(a), p:getY() + dist * math.sin(a), p:getX(), p:getY(), 3)
end

-- one live trial: a zombie at `deg` degrees (0 = the player's facing, +x), `dist` tiles away; the landing is read at the update the wound appears
local function trial(tag, deg, dist, opts)
	opts = opts or {}
	reset()
	L.settle()
	reset()
	face(1, 0)
	Pz.wait(3)
	if opts.asleep then Pz.call(p, "setAsleep", true) Pz.wait(2) end
	local z = placeAt(deg, dist)
	if not z then Pz.log({ ev = "nozombie", tag = tag }) return end
	L.engage({ z })
	local before = snap()
	local t0 = Pz.n()
	local attacked, landed = false, false
	local row
	local lastState
	for u = 1, 320 do
		Pz.wait(1)
		local st = S(Pz.call(z, "getCurrentStateName"))
		if st == "AttackState" and lastState ~= "AttackState" then attacked = true row = row or { startAt = u } end
		lastState = st
		local i, a, b = changed(before)
		if i then
			local zx, zy = z:getX() - p:getX(), z:getY() - p:getY()
			local f = Pz.call(p, "getForwardDirection")
			local ang = math.deg(math.atan2(zy, zx)) - (f and math.deg(math.atan2(f:getY(), f:getX())) or 0)
			local r = { ev = "land", tag = tag, deg = deg, dist = dist, u = u, attackStart = row and row.startAt, part = a.name, partidx = i - 1, wk = a.k, health = a.h, was = b.k,
				overall0 = overall(), hp0 = Pz.call(p, "getHealth"), bdhealth0 = Pz.call(bd, "getHealth"), pain0 = pain(), react0 = S(Pz.call(p, "getHitReaction")), state0 = S(Pz.call(p, "getCurrentStateName")),
				side = S(Pz.call(p, "testDotSide", z)), att = S(Pz.call(p, "getSurroundingAttackingZombies")), facing = facing(), rel = string.format("%.3f,%.3f", zx, zy), angle = ang,
				zstate = st, stress = Pz.call(p:getStats(), "get", CharacterStat.STRESS), panic = Pz.call(p:getStats(), "get", CharacterStat.PANIC), asleep0 = Pz.call(p, "isAsleep") and true or false,
				var0 = S(Pz.call(p, "getVariableString", "hitreaction")) }
			local later = {}
			for k = 1, 10 do
				Pz.wait(1)
				if k == 1 then r.pain1 = pain() r.overall1 = overall() r.react1 = S(Pz.call(p, "getHitReaction")) r.state1 = S(Pz.call(p, "getCurrentStateName")) r.asleep1 = Pz.call(p, "isAsleep") and true or false end
				if k == 2 then r.pain2 = pain() end
				if k == 5 then r.pain5 = pain() end
				if k == 10 then r.pain10 = pain() r.overall10 = overall() r.state10 = S(Pz.call(p, "getCurrentStateName")) r.asleep10 = Pz.call(p, "isAsleep") and true or false end
			end
			Pz.log(r)
			landed = true
			break
		end
		if attacked and st ~= "AttackState" and u - row.startAt > 90 then break end
	end
	if attacked and not landed then Pz.log({ ev = "miss", tag = tag, deg = deg, dist = dist, startAt = row and row.startAt }) end
	if not attacked then Pz.log({ ev = "noattack", tag = tag, deg = deg, dist = dist }) end
	L.clear({ z })
end

local function blockDirs()
	for rep = 1, G.dn do
		for deg = 0, 315, 45 do trial("dirs", deg, 0.7) end
	end
end
local function blockSides()
	local order = { { "front", 0 }, { "behind", 180 }, { "left", 90 }, { "right", 270 } }
	for rep = 1, G.n do
		for _, s in ipairs(order) do trial("side_" .. s[1], s[2], 0.7) end
	end
end
local function blockSleep()
	for rep = 1, 6 do
		trial("sleep_front", 0, 0.7, { asleep = true })
		trial("sleep_behind", 180, 0.7, { asleep = true })
	end
end

-- the attackers cell: `k` zombies behind the player; windows of direct calls at the first update the count reads k
local function mkRow(z, tag)
	return { z = z, tag = tag }
end
local function seriesCalls(z, N)
	local cnt, raw = {}, {}
	for i = 1, N do
		Pz.call(bd, "RestoreToFullHealth")
		setPain(0)
		Pz.call(bd, "AddRandomDamageFromZombie", z, "", -1)
		local k, part, loss = "n", -1, 0
		for j, bp in ipairs(partList()) do
			local kk = ""
			for _, q in ipairs(KINDS) do if Pz.call(bp, q[1]) then kk = q[2] break end end
			if kk ~= "" then k, part, loss = kk, j - 1, 100 - (Pz.call(bp, "getHealth") or 100) break end
		end
		cnt[k] = (cnt[k] or 0) + 1
		raw[#raw + 1] = string.format("%s%d %.3f", k, part, loss)
	end
	return cnt, table.concat(raw, ";")
end
local function window(k, rep)
	reset()
	L.settle()
	reset()
	face(1, 0)
	Pz.wait(3)
	local zs = {}
	local degs = { 180, 160, 200 }
	for i = 1, k do
		local z = placeAt(degs[i], 0.7)
		if z then zs[#zs + 1] = z end
	end
	L.engage(zs)
	local done = false
	for u = 1, 300 do
		Pz.wait(1)
		local n = Pz.call(p, "getSurroundingAttackingZombies")
		if type(n) == "number" and n >= k then
			local side = S(Pz.call(p, "testDotSide", zs[1]))
			local st = {}
			for i, z in ipairs(zs) do st[#st + 1] = S(Pz.call(z, "getCurrentStateName")) .. ":" .. string.format("%.2f", L.dist(p, z)) end
			local cnt, raw = seriesCalls(zs[1], 1000)
			Pz.log({ ev = "mser", tag = "multi_k" .. k, rep = rep, attackers = n, side = side, N = 1000, count = cnt, states = table.concat(st, ","), raw = raw, u = u,
				melee = Pz.call(p, "getMeleeCombatMod"), strength = S(getSandboxOptions():getOptionByName("ZombieLore.Strength"):getValue()) })
			done = true
			break
		end
	end
	if not done then Pz.log({ ev = "mwindow_none", tag = "multi_k" .. k, rep = rep }) end
	L.clear(zs)
end
local function blockMulti()
	for rep = 1, G.reps do
		for _, k in ipairs({ 1, 2, 3 }) do window(k, rep) end
	end
end

L.world(false)
Pz.set("ZombieLore.ZombiesDragDown", false)
Pz.set("ZombieLore.Strength", 2)
Pz.call(p, "setNoClip", false)
Pz.log({ ev = "d1_start", blocks = table.concat(G.blocks, ","), n = G.n })
L.optionNote("d1")
if has("dirs") then blockDirs() end
if has("sides") then blockSides() end
if has("sleep") then blockSleep() end
if has("multi") then blockMulti() end
Pz.log({ ev = "d1_end" })
