-- WPN-PROBE traversal drops (spec/sim/weapon-equip.md WE16, WE17; ledger weapon.equip.drops.both.001) on the stock client: items in the hands, then (1) falls from a
-- set height, (2) sprint and run vaults of a low metal fence (a stumble is the game's own draw: the character is clumsy and obese at Fitness 0, as stumble_keys.lua),
-- counted per Nimble level, until `want` stumbles were seen or `tries` trials were made. Per trial one "dp_trial" line: the fence outcome (success, fall), the hands
-- before and after, the update (from the start of the climb state) at which the hands changed and the state and animation node then, the events of the hands
-- (OnEquipPrimary, OnEquipSecondary, onItemFall), the holes of the worn clothing before and after. Nothing is tuned: the trait and skill set-up is only to make a
-- stumble likely enough to count. Hands per trial rotate: A hammer primary and knife secondary, B a bat in both hands, C a hammer in the primary hand only, N empty hands (the reference for the stumble rate and the speed).
-- Run: as a block of a session suite, see tests/oracle/weapons/README.md ("Round two"); the blocks are chosen by Pz.g2.blocks / Pz.m1.blocks / the DP_* globals.
-- Settings (globals set by drop_run.lua or a pilot file): DP_WANT (stumbles per Nimble level, default 80), DP_TRIES (trials cap per level, default 260),
-- DP_LEVELS (default 0 and 5), DP_FALLS (reps of each fall height, default 4: the four hands kinds), DP_SPRINT (sprint trials per fence and direction at Nimble 0, default 40). The run vaults at the low wood fence are the counted block (the stumble rate with the sprint key was 0 of 12 at the low metal fence with items in the hands).
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
Pz.call(p, "setGodMod", false)
Pz.noGod = true
local WANT = tonumber(rawget(_G, "DP_WANT") or 80)
local TRIES = tonumber(rawget(_G, "DP_TRIES") or 260)
local LEVELS = rawget(_G, "DP_LEVELS") or { 0, 5 }
local FALLS = tonumber(rawget(_G, "DP_FALLS") or 4)
local SPRINT_TRIALS = tonumber(rawget(_G, "DP_SPRINT") or 40)
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function ty(it) if it == nil then return "nil" end local ok, v = pcall(function() return it:getFullType() end) return ok and v or S(it) end
local function hands() return "P=" .. ty(p:getPrimaryHandItem()) .. " S=" .. ty(p:getSecondaryHandItem()) end

local FENCES = {
	lowmetal = { edge = "N", cx = 10690.0, cy = 9373.0 },
	lowwood = { edge = "N", cx = 10663.0, cy = 9383.0 },
}
local DIRS = { W = { keys = { "w" }, dx = -1, dy = -1 }, WD = { keys = { "w", "d" }, dx = 0, dy = -1 } }
local LANE = 4.5
local PARTS = { "Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin",
	"UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R" }
local function heal()
	p:getBodyDamage():RestoreToFullHealth()
	for _, n in ipairs(PARTS) do p:getBodyDamage():getBodyPart(BodyPartType[n]):setStiffness(0) end
	p:getStats():set(CharacterStat.ENDURANCE, 0.7)
end
local function stateName() return Pz.call(p, "getCurrentStateName") end
local function vs(name) local ok, v = pcall(function() return p:getVariableString(name) end) return ok and v or nil end
local function settle(cap)
	local n0 = Pz.n()
	while Pz.n() - n0 < cap do
		if stateName() == "IdleState" and not p:isOnFloor() and not p:isbFalling() then return Pz.n() - n0 end
		Pz.wait(1)
	end
	return -1
end

-- the holes of the worn clothing, as the sum over the worn items and a list of the parts with a hole
local function holes()
	local total, list = 0, {}
	pcall(function()
		local w = p:getWornItems()
		for i = 0, w:size() - 1 do
			local it = w:getItemByIndex(i)
			if it then
				local h = Pz.call(it, "getHolesNumber")
				if h and h > 0 then total = total + h list[#list + 1] = ty(it) .. "=" .. h end
			end
		end
	end)
	return total, table.concat(list, ",")
end

local ev = {}
local base = 0
for _, n in ipairs({ "OnEquipPrimary", "OnEquipSecondary", "onItemFall", "OnClothingUpdated" }) do
	if Events[n] then Events[n].Add(function(a, b) ev[#ev + 1] = n .. "@" .. (Pz.n() - base) .. (n == "onItemFall" and (":" .. ty(a)) or "") end) end
end

local function clearGround(items)
	for _, it in ipairs(items) do
		pcall(function() local wi = it:getWorldItem() if wi then wi:removeFromWorld() wi:removeFromSquare() end end)
	end
end
local function giveHands(kind)
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) p:getInventory():RemoveAll("Base.Hammer") p:getInventory():RemoveAll("Base.BaseballBat") p:getInventory():RemoveAll("Base.KitchenKnife") end)
	local items = {}
	if kind == "A" then
		local h, k = instanceItem("Base.Hammer"), instanceItem("Base.KitchenKnife")
		p:getInventory():AddItem(h) p:getInventory():AddItem(k)
		p:setPrimaryHandItem(h) p:setSecondaryHandItem(k) items = { h, k }
	elseif kind == "B" then
		local b = instanceItem("Base.BaseballBat")
		p:getInventory():AddItem(b) p:setPrimaryHandItem(b) p:setSecondaryHandItem(b) items = { b }
	elseif kind == "N" then
		items = {}
	else
		local h = instanceItem("Base.Hammer")
		p:getInventory():AddItem(h) p:setPrimaryHandItem(h) items = { h }
	end
	return items
end

local function setup(level)
	pcall(function() p:getCharacterTraits():add(CharacterTrait.CLUMSY) end)
	pcall(function() p:getCharacterTraits():add(CharacterTrait.OBESE) end)
	pcall(function() p:setPerkLevelDebug(Perks.Fitness, 0) end)
	pcall(function() p:setPerkLevelDebug(Perks.Nimble, level) end)
	Pz.log({ ev = "dp_setup", nimble = Pz.call(p, "getPerkLevel", Perks.Nimble), fitness = Pz.call(p, "getPerkLevel", Perks.Fitness) })
end

-- a hard or light fall: the player is set `h` above the floor and drops
local function fall(kind, h, rep)
	Pz.tpHold(C.x, C.y, 0, 45, 6) Pz.wait(45) M.quiet(false) heal()
	local items = giveHands(kind)
	Pz.wait(5)
	ev = {} base = Pz.n()
	local h0, hbefore, holes0 = p:getBodyDamage():getHealth(), hands(), holes()
	p:setZ(h) Pz.call(p, "setLastZ", h)
	local n0 = Pz.n()
	local changed = nil
	while Pz.n() - n0 < 400 and (p:getZ() > 0.001 or Pz.n() - n0 < 3) do
		Pz.wait(1)
		if not changed and hands() ~= hbefore then changed = Pz.n() - n0 end
	end
	local landed = Pz.n() - n0
	for i = 1, 90 do
		Pz.wait(1)
		if not changed and hands() ~= hbefore then changed = Pz.n() - n0 end
	end
	local holes1, hl = holes()
	Pz.log({ ev = "dp_fall", kind = kind, h = h, rep = rep, fallUpdates = landed, handsBefore = hbefore, handsAfter = hands(), changedAt = changed, events = table.concat(ev, " "),
		severity = S(Pz.call(p, "getFallSpeedSeverity")), impact = Pz.call(p, "getImpactIsoSpeed"), dhealth = h0 - p:getBodyDamage():getHealth(), holes = holes1, holeList = hl, state = stateName() })
	clearGround(items)
	settle(900)
	if p:isDead() then Pz.log({ ev = "dp_dead", where = "fall" }) return false end
	return true
end

-- one vault trial at `fence` going `dir` with the gait key held (alt sprint, shift run)
local function vault(tag, fence, dir, gaitKey, kind, level)
	local f, d = FENCES[fence], DIRS[dir]
	Pz.tpHold(f.cx - d.dx * LANE, f.cy - d.dy * LANE, 0, 30, 6)
	local len = math.sqrt(d.dx * d.dx + d.dy * d.dy)
	Pz.call(p, "setForwardDirection", Vector2.new(d.dx / len, d.dy / len))
	Pz.wait(30)
	M.quiet(false) heal()
	if Pz.call(p, "isSneaking") then Pz.key("c", true) Pz.wait(2) Pz.key("c", false) Pz.wait(2) end
	local items = giveHands(kind)
	Pz.wait(5)
	local hbefore, holes0 = hands(), holes()
	ev = {} base = Pz.n()
	local held = {}
	for _, k in ipairs(d.keys) do held[#held + 1] = k end
	held[#held + 1] = gaitKey
	M.hold(held, true)
	local n0, outcome, started = Pz.n(), nil, nil
	while Pz.n() - n0 < 360 do
		Pz.wait(1)
		if stateName() == "ClimbOverFenceState" then outcome = vs("ClimbFenceOutcome") started = Pz.n() break end
	end
	local spr, runn, mvs = Pz.call(p, "isSprinting"), Pz.call(p, "isRunning"), Pz.call(p, "getMoveSpeed")
	local changed, changedState, changedNode = nil, nil, nil
	local sawStates = {}
	if started then
		while Pz.n() - started < 360 do
			Pz.wait(1)
			local st = stateName()
			if sawStates[#sawStates] ~= st then sawStates[#sawStates + 1] = st end
			if not changed and hands() ~= hbefore then changed = Pz.n() - started changedState = st changedNode = Pz.call(p, "getAnimationStateName") end
			if Pz.n() - started > 30 and st == "IdleState" and not p:isOnFloor() and not p:isbFalling() then break end
		end
	end
	M.release({ "w", "a", "s", "d", "shift", "alt" })
	Pz.wait(20)
	local holes1, hl = holes()
	Pz.log({ ev = "dp_trial", tag = tag, fence = fence, dir = dir, gait = gaitKey == "alt" and "sprint" or "run", kind = kind, nimble = level, outcome = outcome, startedAt = started and (started - n0) or nil,
		handsBefore = hbefore, handsAfter = hands(), changedAt = changed, changedState = changedState, changedNode = changedNode, states = table.concat(sawStates, ">"),
		events = table.concat(ev, " "), holes0 = holes0, holes1 = holes1, sprinting = S(spr), running = S(runn), moveSpeed = mvs, weight = p:getInventory():getCapacityWeight(), holeList = hl, state = stateName() })
	clearGround(items)
	settle(600)
	if p:isDead() then Pz.log({ ev = "dp_dead", where = "vault" }) return nil end
	return outcome
end

-- the trials of one block until `want` stumbles
local function block(label, fence, dir, gaitKey, level, want, tries)
	local stumbles, n = 0, 0
	local kinds = { "A", "B", "C", "N" }
	while stumbles < want and n < tries do
		n = n + 1
		local outcome = vault(label .. ".t" .. n, fence, dir, gaitKey, kinds[(n - 1) % 4 + 1], level)
		if outcome == nil and p:isDead() then break end
		if outcome == "fall" then stumbles = stumbles + 1 end
	end
	Pz.log({ ev = "dp_block_done", label = label, level = level, trials = n, stumbles = stumbles })
end

setup(0)
for _, h in ipairs({ 0.4, 1.0, 1.15, 1.3, 1.45, 1.6, 2.6 }) do
	for rep = 1, FALLS do
		if not fall(({ "A", "B", "C", "N" })[(rep - 1) % 4 + 1], h, rep) then break end
	end
end
-- the sprint vaults (a stumble after a sprint vault is the VaultSprintFallLanded case; the rate is low, so a fixed number of trials) and the run vaults counted to `want` stumbles per Nimble level
setup(0)
block("sprint_lowwood_W.N0", "lowwood", "W", "alt", 0, 1000, SPRINT_TRIALS)
block("sprint_lowwood_WD.N0", "lowwood", "WD", "alt", 0, 1000, SPRINT_TRIALS)
block("sprint_lowmetal_WD.N0", "lowmetal", "WD", "alt", 0, 1000, SPRINT_TRIALS)
for _, level in ipairs(LEVELS) do
	setup(level)
	block("run_lowwood_W.N" .. level, "lowwood", "W", "shift", level, WANT, TRIES)
end
if not Pz.suite then Pz.done() end
