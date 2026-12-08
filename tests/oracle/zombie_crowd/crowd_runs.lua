-- ZOMBIE-CROWD on the stock client (2026-11-22; spec/sim/zombie-crowd.md; QUESTIONS "ZOMBIE-CROWD"): several zombies in contact with a standing player.
-- Blocks (Pz.zc.blocks, in this order of the file): sep, att, keys, trip, hurt.   Pz.zc.pilot = true runs one repeat of each cell (the counts below are the full session's).
--   sep   N zombies on spiral places 3 to 7 tiles round the standing player (the places of tools/parity/client_window/window_checks.py crowd), all made aware at once, 25 s:
--         N = 5, 20, 50 with the speeds shambler, fast shambler, sprinter in turn (the ours-comparable set), and N = 20 all shamblers and all sprinters. Player in god mode, hands empty, no keys.
--   att   k = 1, 2, 3, 5, 8 shamblers evenly round the player at 2.5 tiles, 35 s; every state change of every zombie is logged with its update, so each attack's start, length and gap is read.
--   keys  k = 1 and 3 shamblers; the player's keys for 6 s from the first update it is in the hit reaction of a bite (20 or more updates after the first attack began): none, w, shift+w, s, space (shove), click, ctrl+click.
--   trip  batches of 40 sprinters on places 8 to 12 tiles round the player (made aware), 7 s each; every update counts the zombies walking toward the player and logs any zombie that is
--         tripping, bumped, falling, on the floor, or in a state outside the known list (the rate of a trip is its count over the walking updates).
--   hurt  the player NOT in god mode, k = 1 and 2 shamblers at 2.5 tiles, 15 s or three wound changes: every change of a body part's wound, with the attackers at that moment.
-- The player stands (god mode on, set by the mod at every update; blocks hurt turns it off). Run as a session: crowd_run.py writes the wrapper.
local L = Pz.lib("crowd_lib.lua")
local M, p, C = L.M, L.p, L.C
local G = Pz.zc or { blocks = { "sep", "att", "keys", "trip", "hurt" } }
local function reps(full) if G.pilot then return 1 end return full end
local function has(name) for _, b in ipairs(G.blocks) do if b == name then return true end end return false end
local function S(v) if v == nil then return "nil" end return tostring(v) end

local function between() Pz.noGod = false L.god(true) Pz.key("ctrl", false) Pz.key("shift", false) Pz.key("w", false) L.restoreBody() L.settle() L.recover(900) end

----------------------------------------------------------------------- sep
local SEP_SPEEDS = { 3, 2, 1 }      -- shambler, fast shambler, sprinter (the order of window_checks.py)
local function sepTrial(tag, n, mode)
	between()
	local places = L.ringPlaces(n, 3.0, 7.0)
	local want = {}
	for i, off in ipairs(places) do
		local option = (mode == "mixed") and SEP_SPEEDS[(i - 1) % 3 + 1] or (mode == "shambler" and 3 or 1)
		want[#want + 1] = { off = off, option = option, i = i }
	end
	table.sort(want, function(a, b) if a.option ~= b.option then return a.option < b.option end return a.i < b.i end)
	local zs = {}
	for _, w in ipairs(want) do
		local z = L.zombieAt(C.x + w.off[1], C.y + w.off[2], C.x, C.y, w.option)
		if z then zs[#zs + 1] = z end
	end
	L.engage(zs)
	L.optionNote(tag)
	L.zinfo(tag, zs)
	local w = L.watch(tag, zs, 6)
	local n0 = Pz.n()
	for u = 1, 1500 do
		Pz.wait(1)
		L.step(w)
	end
	Pz.log({ ev = "trial_end", tag = tag, cell = "sep", n = n, mode = mode, made = #zs, updates = Pz.n() - n0, dead = Pz.call(p, "isDead") and true or false })
	L.clear(zs)
end

local function blockSep()
	local plan = { { 5, "mixed", 4 }, { 20, "mixed", 3 }, { 50, "mixed", 2 }, { 20, "shambler", 2 }, { 20, "sprinter", 2 } }
	for _, e in ipairs(plan) do
		for rep = 1, reps(e[3]) do
			sepTrial(string.format("sep_n%d_%s_r%d", e[1], e[2], rep), e[1], e[2])
		end
	end
end

----------------------------------------------------------------------- att
local function ring(k, radius, a0)
	local zs = {}
	for i = 1, k do
		local a = a0 + (i - 1) * 2 * math.pi / k
		local z = L.zombieAt(p:getX() + radius * math.cos(a), p:getY() + radius * math.sin(a), p:getX(), p:getY(), 3)
		if z then zs[#zs + 1] = z end
	end
	return zs
end

local function attTrial(tag, k, rep)
	between()
	local zs = ring(k, 2.5, (rep * 1.7 + k) % (2 * math.pi))
	L.engage(zs)
	L.optionNote(tag)
	L.zinfo(tag, zs)
	local w = L.watch(tag, zs, 6)
	for u = 1, 2100 do
		Pz.wait(1)
		L.step(w)
	end
	Pz.log({ ev = "trial_end", tag = tag, cell = "att", k = k, made = #zs, attacks = table.concat(w.attacks, ","), dead = Pz.call(p, "isDead") and true or false })
	L.clear(zs)
end

local function blockAtt()
	for _, k in ipairs({ 1, 2, 3, 5, 8 }) do
		for rep = 1, reps(3) do
			attTrial(string.format("att_k%d_r%d", k, rep), k, rep)
		end
	end
end

----------------------------------------------------------------------- keys
local KEY_VARIANTS = { "none", "w", "shift_w", "s", "space", "click", "ctrl_click" }
local function applyKeys(variant, updates)
	if variant == "none" then Pz.wait(updates)
	elseif variant == "w" then Pz.key("w", true) Pz.wait(updates) Pz.key("w", false)
	elseif variant == "s" then Pz.key("s", true) Pz.wait(updates) Pz.key("s", false)
	elseif variant == "shift_w" then Pz.key("shift", true) Pz.key("w", true) Pz.wait(updates) Pz.key("w", false) Pz.key("shift", false)
	elseif variant == "space" then
		for _ = 1, math.floor(updates / 60) do Pz.key("space", true) Pz.wait(4) Pz.key("space", false) Pz.wait(56) end
	elseif variant == "click" then
		for _ = 1, math.floor(updates / 60) do Pz.button(true) Pz.wait(4) Pz.button(false) Pz.wait(56) end
	elseif variant == "ctrl_click" then
		Pz.mouse(900, 360) Pz.key("ctrl", true) Pz.wait(20)
		for _ = 1, math.floor((updates - 20) / 60) do Pz.button(true) Pz.wait(4) Pz.button(false) Pz.wait(56) end
		Pz.key("ctrl", false)
	end
end

local function keysTrial(tag, k, variant)
	between()
	local zs = ring(k, 2.5, (k * 2.3) % (2 * math.pi))
	L.engage(zs)
	local w = L.watch(tag, zs, 6)
	local contactAt, grabbedAt
	for u = 1, 1200 do
		Pz.wait(1)
		local _, att = L.step(w)
		if att > 0 and not contactAt then contactAt = u end
		if contactAt and u - contactAt >= 20 and Pz.call(p, "getCurrentStateName") == "PlayerHitReactionState" then grabbedAt = u break end
	end
	Pz.log({ ev = "keys_start", tag = tag, k = k, variant = variant, t = Pz.n() - w.n0, contact = contactAt, grabbed = grabbedAt and true or false, px = p:getX() - C.x, py = p:getY() - C.y,
		ps = S(Pz.call(p, "getCurrentStateName")) })
	local x0, y0, n1 = p:getX(), p:getY(), Pz.n()
	local keysDone = false
	Pz.spawn(function() applyKeys(variant, 360) keysDone = true end)
	for u = 1, 420 do
		Pz.wait(1)
		L.step(w)
		if keysDone and u >= 380 then break end
	end
	Pz.log({ ev = "keys_end", tag = tag, k = k, variant = variant, moved = M.dist(p, x0, y0), dx = p:getX() - x0, dy = p:getY() - y0, updates = Pz.n() - n1,
		attacks = table.concat(w.attacks, ","), dead = Pz.call(p, "isDead") and true or false })
	Pz.key("ctrl", false) Pz.key("shift", false) Pz.key("w", false) Pz.key("s", false)
	L.clear(zs)
end

local function blockKeys()
	for rep = 1, reps(3) do
		for _, k in ipairs({ 1, 3 }) do
			for _, v in ipairs(KEY_VARIANTS) do
				keysTrial(string.format("keys_k%d_%s_r%d", k, v, rep), k, v)
			end
		end
	end
end

----------------------------------------------------------------------- trip
local KNOWN = { WalkTowardState = true, PathFindState = true, LungeState = true, AttackState = true, ZombieIdleState = true, StaggerBackState = true, ClimbOverFenceState = true,
	ClimbOverWallState = true, ZombieEatBodyState = true }
local KNOWN_ANIM = { ["nil"] = true, walktoward = true, idle = true, lunge = true, attack = true, pathfind = true, staggerback = true, eatbody = true, climbfence = true, climbwall = true }
local ODD_FLAGS = { "isTripping", "isBumped", "isBumpFall", "isFalling", "isOnFloor", "isKnockedDown", "isFakeDead" }
local ODD_VARS = { "bumped", "bBumped", "bBumpFall", "BumpFall", "trip", "bTrip", "tripping", "bFalling", "bKnockedDown" }

-- the key of a zombie's present condition: state, animation state, and every flag or variable that is on; a key outside the known set is logged when it appears
local function oddKey(z)
	local st = Pz.call(z, "getCurrentStateName")
	local an = tostring(Pz.call(z, "getAnimationStateName"))
	local flags = {}
	for _, f in ipairs(ODD_FLAGS) do if Pz.call(z, f) then flags[#flags + 1] = f end end
	for _, v in ipairs(ODD_VARS) do if Pz.call(z, "getVariableBoolean", v) then flags[#flags + 1] = "v:" .. v end end
	local bump = Pz.call(z, "getBumpType")
	if bump ~= nil and tostring(bump) ~= "" then flags[#flags + 1] = "bump:" .. tostring(bump) end
	local key = tostring(st) .. "/" .. an .. (#flags > 0 and ("+" .. table.concat(flags, "+")) or "")
	return key, st, an, #flags > 0
end

local function tripBatch(tag, count, seed, control)
	between()
	local zs = {}
	for i = 1, count do
		local a = (i * 2.399963 + seed) % (2 * math.pi)
		local r = 8 + 4 * ((i * 0.61803) % 1)
		local x, y = C.x + r * math.cos(a), C.y + r * math.sin(a)
		local z = L.zombieAt(x, y, C.x, C.y, 1)
		if z then zs[#zs + 1] = z end
	end
	L.engage(zs)
	L.optionNote(tag)
	L.zinfo(tag, zs)
	local walking, total, odd, last = 0, 0, 0, {}
	local counts = {}
	for u = 1, 420 do
		Pz.wait(1)
		if control and u == 100 then for i = 1, 5 do if zs[i] then Pz.call(zs[i], "setTripping", true) end end end
		for i, z in ipairs(zs) do
			local key, st, an, flagged = oddKey(z)
			counts[key] = (counts[key] or 0) + 1
			total = total + 1
			if st == "WalkTowardState" or st == "LungeState" or st == "PathFindState" then walking = walking + 1 end
			if last[i] ~= key and (flagged or not KNOWN[st] or not KNOWN_ANIM[an]) then
				odd = odd + 1
				Pz.log({ ev = "odd", tag = tag, t = u, z = i, key = key, from = tostring(last[i]), d = L.dist(p, z), wt = tostring(Pz.call(z, "getWalkType")) })
			end
			last[i] = key
		end
	end
	local parts = {}
	for k, v in pairs(counts) do parts[#parts + 1] = k .. "=" .. v end
	table.sort(parts)
	Pz.log({ ev = "trial_end", tag = tag, cell = "trip", made = #zs, zombie_updates = total, walking_updates = walking, odd = odd, counts = table.concat(parts, ";") })
	L.clear(zs)
end

-- a control that does not depend on the trip rule: a zombie standing 5 tiles ahead and made aware, the player sprinting into it for 4 s; what the detection reads is logged
local function bumpControl(tag)
	between()
	local z = L.zombieAt(p:getX(), p:getY() - 5, p:getX(), p:getY(), 3)
	if not z then return end
	L.engage({ z })
	Pz.key("shift", true) Pz.key("w", true)
	local last = nil
	for u = 1, 240 do
		Pz.wait(1)
		local key = oddKey(z)
		if key ~= last then Pz.log({ ev = "odd", tag = tag, t = u, z = 1, key = key, from = tostring(last), d = L.dist(p, z), wt = "bump control" }) last = key end
	end
	Pz.key("w", false) Pz.key("shift", false)
	Pz.log({ ev = "trial_end", tag = tag, cell = "tripcontrol", made = 1 })
	L.clear({ z })
end

local function blockTrip()
	for b = 1, reps(8) do
		tripBatch("trip_b" .. b, 40, b * 0.9)
	end
	tripBatch("tripcontrol_b1", 40, 0.3, true)      -- control one: five zombies are made to trip by hand at update 100 (setTripping)
	bumpControl("tripcontrol_bump")                 -- control two: the player sprints into a zombie
end

----------------------------------------------------------------------- hurt
local function partList()
	local parts = Pz.call(p:getBodyDamage(), "getBodyParts")
	local out = {}
	if parts then for i = 0, parts:size() - 1 do out[#out + 1] = parts:get(i) end end
	return out
end
local function partName(bp) return tostring(Pz.call(bp, "getType")) end
local function signature(bp)
	return table.concat({ S(Pz.call(bp, "bitten")), S(Pz.call(bp, "scratched")), S(Pz.call(bp, "isCut")), S(Pz.call(bp, "isDeepWounded")) }, "|")
end
local function readPart(bp)
	return { part = partName(bp), bitten = Pz.call(bp, "bitten"), scratched = Pz.call(bp, "scratched"), cut = Pz.call(bp, "isCut"), deep = Pz.call(bp, "isDeepWounded"),
		bleeding = Pz.call(bp, "bleeding"), bleed_time = Pz.call(bp, "getBleedingTime"), infected_wound = Pz.call(bp, "isInfectedWound"), health = Pz.call(bp, "getHealth") }
end

local function hurtTrial(tag, k)
	Pz.key("ctrl", false)
	L.restoreBody()
	L.god(false)
	L.settle()
	L.recover(900)
	local zs = ring(k, 2.5, (k * 3.1) % (2 * math.pi))
	L.engage(zs)
	L.optionNote(tag)
	L.zinfo(tag, zs)
	local w = L.watch(tag, zs, 6)
	local sig = {}
	for _, bp in ipairs(partList()) do sig[partName(bp)] = signature(bp) end
	local events, dead = 0, false
	for u = 1, 900 do
		Pz.wait(1)
		local t, att = L.step(w)
		for _, bp in ipairs(partList()) do
			local name = partName(bp)
			local now = signature(bp)
			if now ~= sig[name] then
				sig[name] = now
				events = events + 1
				local r = readPart(bp)
				r.ev = "wound" r.tag = tag r.t = t r.att = att r.k = k r.n_change = events r.hp = Pz.call(p, "getHealth") r.psig = Pz.call(p, "getCurrentStateName")
				r.dd = Pz.call(p, "isDeathDragDown") and true or false
				Pz.log(r)
			end
		end
		if Pz.call(p, "isDead") then dead = true break end
		if events >= 3 then break end
	end
	Pz.log({ ev = "trial_end", tag = tag, cell = "hurt", k = k, made = #zs, wounds = events, attacks = table.concat(w.attacks, ","), dead = dead })
	L.clear(zs)
	L.god(true)
	L.restoreBody()
	return dead
end

local function blockHurt()
	for rep = 1, reps(6) do
		for _, k in ipairs({ 1, 2 }) do
			if hurtTrial(string.format("hurt_k%d_r%d", k, rep), k) then return end
		end
	end
end

----------------------------------------------------------------------- run
L.world(true)
Pz.log({ ev = "zc_start", blocks = table.concat(G.blocks, ","), pilot = G.pilot and true or false })
if has("sep") then blockSep() end
if has("att") then blockAtt() end
if has("keys") then blockKeys() end
if has("trip") then blockTrip() end
if has("hurt") then blockHurt() end
Pz.log({ ev = "zc_end" })
