-- WPN-PROBE-GUN-4 on the stock client (spec/sim/weapon-firearms.md WF15 to WF23; ledger weapon.gun.* reload rows): every reload, rack, magazine and unload action of
-- the shipped Lua on a pistol, a pump shotgun, a revolver and a bolt rifle at Reloading 0 and 10: the number of updates each action takes at the real frame
-- rate (the queue read per update), the order of the actions the automatic reload queues, and the item state after each step (rounds, chamber, spent cases,
-- magazine, jam, the rounds and magazines left in the inventory). The gun is read from its own script (ammunition type, magazine type), so no item name of a
-- round is assumed. The actions end by their animation events, so only the client runs them. One "gun_step" line per step. Run (alone):
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label gun4 --script tests/oracle/weapons/gun_reload.lua --seconds 2400
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
Pz.call(p, "setGodMod", true)
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR:" .. S(v):sub(1, 100) end
local function ty(it) if it == nil then return "nil" end local ok, v = pcall(function() return it:getFullType() end) return ok and v or S(it) end
local function count(c) local t, it = {}, c:getItems() for i = 0, it:size() - 1 do local k = ty(it:get(i)) t[k] = (t[k] or 0) + 1 end local o = {} for k, v in pairs(t) do o[#o + 1] = k .. "x" .. v end table.sort(o) return table.concat(o, ",") end

-- the item of an ammunition id of the gun's script (the ids are lower case with a module prefix; the items are named by the install's own item list)
local ROUND_ITEM = { ["base:bullets_9mm"] = "Base.Bullets9mm", ["base:shotgun_shells"] = "Base.ShotgunShells", ["base:bullets_357"] = "Base.Bullets357",
	["base:bullets_308"] = "Base.308Bullets", ["base:bullets_556"] = "Base.556Bullets", ["base:bullets_38"] = "Base.Bullets38", ["base:bullets_45"] = "Base.Bullets45",
	["base:bullets_44"] = "Base.Bullets44", ["base:bullets_3030"] = "Base.3030Bullets" }
local function roundItem(ammoId) return ROUND_ITEM[ammoId] or ammoId end

local function setReloading(level)
	pcall(function() p:setPerkLevelDebug(Perks.Reloading, level) end)
	Pz.log({ ev = "gun_skill", asked = level, reloading = Pz.call(p, "getPerkLevel", Perks.Reloading) })
end

local function gunState(g)
	local function f(name) return S(try(function() return g[name](g) end)) end
	return "rounds=" .. f("getCurrentAmmoCount") .. "/" .. f("getMaxAmmo") .. " chamber=" .. f("isRoundChambered") .. " spent=" .. f("getSpentRoundCount") .. " jam=" .. f("isJammed")
		.. " clip=" .. f("isContainsClip") .. " cond=" .. f("getCondition")
end

local function rackable(g) return S(try(function() return g:getMagazineType() end)) end

local function reset()
	pcall(function() ISTimedActionQueue.clear(p) end)
	pcall(function() p:StopAllActionQueue() end)
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
	pcall(function() p:getInventory():clear() end)
	Pz.wait(3)
end

local function give(t, n)
	local last
	for _ = 1, (n or 1) do last = p:getInventory():AddItem(t) if not last then Pz.log({ ev = "gun_missing", type = t }) return nil end end
	return last
end

-- one step: queue the action built by make(), count the updates until the queue is empty, log the state before and after
local gunOf, levelOf, tagBase = nil, 0, ""
local evlog, evbase = {}, 0
for _, n in ipairs({ "OnEquipPrimary", "OnEquipSecondary" }) do
	if Events[n] then Events[n].Add(function() evlog[#evlog + 1] = n .. "@" .. (Pz.n() - evbase) end) end
end
local function step(tag, make, magazine)
	local g = gunOf
	local q = ISTimedActionQueue.getTimedActionQueue(p)
	local before = gunState(g)
	local invBefore = count(p:getInventory())
	local magBefore = magazine and gunState(magazine) or nil
	local ok, e = pcall(make)
	if not ok then Pz.log({ ev = "gun_step", gun = tagBase, level = levelOf, tag = tag, err = S(e):sub(1, 160) }) return false end
	local seq, last, n = {}, nil, 0
	local u0 = Pz.n()
	local speed = nil
	local signature, stillFor, stuck = nil, 0, false
	while n < 1500 do
		-- an action that waits for an animation event that never comes: no change of the gun, the magazine or the head action for 300 updates ends the step
		local sig = gunState(g) .. (magazine and gunState(magazine) or "") .. S(q.queue[1] and q.queue[1].Type)
		if sig == signature then stillFor = stillFor + 1 else stillFor, signature = 0, sig end
		if stillFor >= 300 and q.queue[1] then stuck = true ISTimedActionQueue.clear(p) pcall(function() p:StopAllActionQueue() end) end
		local head = q.queue[1]
		local key = head and S(head.Type) or "idle"
		if key ~= last and key ~= "idle" then seq[#seq + 1] = (Pz.n() - u0) .. "=" .. key end
		last = key
		if head and not speed then speed = Pz.call(p, "getVariableFloat", "ReloadSpeed", -999) if speed == -999 then speed = nil end end
		if not head and p:getCharacterActions():size() == 0 then break end
		Pz.wait(1) n = n + 1
	end
	Pz.wait(3)
	Pz.log({ ev = "gun_step", gun = tagBase, level = levelOf, tag = tag, updates = n, stuck = stuck, seq = table.concat(seq, " "), reloadSpeed = speed, before = before, after = gunState(g),
		invBefore = invBefore, invAfter = count(p:getInventory()), magBefore = magBefore, magAfter = magazine and gunState(magazine) or nil,
		isLoading = Pz.call(p, "getVariableBoolean", "isLoading"), tf = getGameTime():getThirtyFPSMultiplier() })
	return true
end

local function auto(tag) return step(tag, function() ISReloadWeaponAction.BeginAutomaticReload(p, gunOf) end) end
local function rack(tag) return step(tag, function() ISTimedActionQueue.add(ISRackFirearm:new(p, gunOf)) end) end
local function unload(tag) return step(tag, function() ISTimedActionQueue.add(ISUnloadBulletsFromFirearm:new(p, gunOf)) end) end
local function eject(tag) return step(tag, function() ISTimedActionQueue.add(ISEjectMagazine:new(p, gunOf)) end) end

local function equipGun(name)
	reset()
	Pz.tpHold(C.x, C.y, 0, 45) Pz.wait(30)
	local g = instanceItem(name)
	p:getInventory():AddItem(g)
	p:setPrimaryHandItem(g)
	local both = try(function() return g:isRequiresEquippedBothHands() end)
	if both == true or try(function() return g:isTwoHandWeapon() end) == true then p:setSecondaryHandItem(g) end
	Pz.wait(30)
	gunOf = g
	local ammo, mag = try(function() return g:getAmmoType() end), try(function() return g:getMagazineType() end)
	Pz.log({ ev = "gun_equipped", gun = name, ammoType = S(ammo), magazineType = S(mag), maxAmmo = S(try(function() return g:getMaxAmmo() end)),
		insertAll = S(try(function() return g:isInsertAllBulletsReload() end)), needClosed = S(try(function() return g:isNeedToBeClosedOnceReload() end)),
		reloadType = S(try(function() return g:getWeaponReloadType() end)), chamberOn = S(try(function() return g:haveChamber() end)), state = gunState(g) })
	return g, S(ammo), S(mag)
end

-- a magazine gun: empty magazine in the bag, rounds loose; the automatic reload loads the magazine, inserts it and racks; then each step apart
local function magazineGun(name, label)
	for _, level in ipairs({ 0, 10 }) do
		setReloading(level)
		tagBase, levelOf = label, level
		local g, ammo, mag = equipGun(name)
		local m = give(mag)
		give(roundItem(ammo), 20)
		step("1.auto_empty_gun_empty_mag_20_rounds", function() ISReloadWeaponAction.BeginAutomaticReload(p, g) end, m)
		rack("2.rack_chambered")
		eject("3.eject_magazine")
		auto("4.auto_after_eject")
		unload("5.unload_with_magazine")
		rack("6.rack_again")
		-- the same from the start, steps apart: load the magazine only, insert only
		reset()
		local g2, a2, m2 = equipGun(name)
		local mg = give(m2)
		give(roundItem(a2), 20)
		step("7.load_bullets_into_magazine", function() ISTimedActionQueue.add(ISLoadBulletsInMagazine:new(p, mg, mg:getMaxAmmo())) end, mg)
		step("8.insert_magazine", function() ISTimedActionQueue.add(ISInsertMagazine:new(p, g2, mg)) end)
		rack("9.rack_first")
		if level == 0 then for i = 1, 20 do rack("10.rack_repeat_" .. i) end end
		-- a full gun
		auto("11.auto_full_gun")
	end
end

-- a loose-loaded gun: rounds in the inventory; the automatic reload loads one round per step; then rack, unload
local function looseGun(name, label)
	for _, level in ipairs({ 0, 10 }) do
		setReloading(level)
		tagBase, levelOf = label, level
		local g, ammo = equipGun(name)
		give(roundItem(ammo), 12)
		auto("1.auto_load_from_empty")
		rack("2.rack")
		unload("3.unload")
		auto("4.auto_load_again")
		auto("5.auto_full_gun")
		-- one round, then pressing reload again
		unload("6.unload_all")
		step("7.load_one_round_then_stop", function() ISReloadWeaponAction.BeginAutomaticReload(p, g) end)
		if level == 0 then for i = 1, 10 do rack("8.rack_repeat_" .. i) end end
	end
end

-- the kind of loading is the gun's own: a magazine type means the magazine path
local function byScript(name, label)
	local mag = S(try(function() return instanceItem(name):getMagazineType() end))
	Pz.log({ ev = "gun_kind", gun = name, magazineType = mag })
	if mag ~= "nil" and mag ~= "" and not mag:find("^ERR") then magazineGun(name, label) else looseGun(name, label) end
end
byScript("Base.Pistol", "pistol")
byScript("Base.Shotgun", "pump_shotgun")
byScript("Base.Revolver", "revolver")
byScript("Base.HuntingRifle", "hunting_rifle")
byScript("Base.AssaultRifle", "assault_rifle")
reset()
if not Pz.suite then Pz.done() end
