-- WPN-PROBE-EQUIP, the hand-leaving rows on the stock client (spec/sim/weapon-equip.md WE12, WE17; ledger weapon.equip.leave.001, weapon.equip.swap.001,
-- weapon.equip.drops.001): (a) a weapon at condition 1 swung at zombies until it breaks: the hands and the inventory after (a bat, a knife); (b) a weapon of
-- condition 0 pressed: does the press leave the hands, does anything take the next weapon; (c) two Molotov cocktails with a lighter in the other hand, thrown
-- one after the other: is the second one in the hand; (d) a zombie that attacks the player with a weapon in each hand: do the hands keep their items. The
-- clicks are real mouse clicks with the aim key held (as combat_client.lua). One "leave_*" line per observation. Run (alone):
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label weapon_leave --script tests/oracle/weapons/weapon_leave.lua --seconds 2400
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
Pz.call(p, "setGodMod", true)
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function ty(it) if it == nil then return "nil" end local ok, v = pcall(function() return it:getFullType() end) return ok and v or S(it) end
local function hands() return "P=" .. ty(p:getPrimaryHandItem()) .. " S=" .. ty(p:getSecondaryHandItem()) .. " var=" .. S(Pz.call(p, "getVariableString", "Weapon")) end
local function count(c) local t, it = {}, c:getItems() for i = 0, it:size() - 1 do local k = ty(it:get(i)) t[k] = (t[k] or 0) + 1 end local o = {} for k, v in pairs(t) do o[#o + 1] = k .. "x" .. v end table.sort(o) return table.concat(o, ",") end

local evs = {}
for _, n in ipairs({ "OnEquipPrimary", "OnEquipSecondary", "OnWeaponSwing", "OnPlayerAttackFinished", "OnHitZombie" }) do
	if Events[n] then Events[n].Add(function() evs[#evs + 1] = n .. "@" .. Pz.n() end) end
end

local function aim_east() Pz.mouse(900, 360) Pz.key("ctrl", true) Pz.wait(20) end
local function settle() Pz.tpHold(C.x, C.y, 0, 45) Pz.wait(30) end
local function clear()
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) p:getInventory():clear() end)
	Pz.wait(3)
end
local function equip(name, both, cond)
	local item = instanceItem(name)
	if cond then pcall(function() item:setCondition(cond) end) end
	p:getInventory():AddItem(item)
	Pz.call(p, "setPrimaryHandItem", item)
	Pz.call(p, "setSecondaryHandItem", both and item or nil)
	return item
end
local function zombieAt(dist)
	local f = p:getForwardDirection()
	local z = Pz.addZombie(p:getX() + dist * f:getX(), p:getY() + dist * f:getY(), 0, "Generic01")
	if z then
		Pz.track({ z })     -- quiet() removes every untracked zombie at each update
		Pz.call(z, "setCanWalk", false) Pz.call(z, "setUseless", true) Pz.call(z, "setHealth", 1000)
		Pz.call(z, "setForwardDirection", Vector2.new(-f:getX(), -f:getY()))
	end
	return z
end
local function click() Pz.button(true) Pz.wait(4) Pz.button(false) end

-- a bite reaction can stay for good once the zombie is removed: wait it out, then clear it by its variables
local function recover()
	for i = 1, 4 do
		if Pz.call(p, "getCurrentStateName") ~= "PlayerHitReactionState" then return true end
		Pz.wait(30)
		if i == 2 then Pz.call(p, "setHitReaction", "") Pz.call(p, "setVariable", "hitreaction", "") end
		if i == 3 then Pz.tpHold(C.x, C.y, 0, 45) end
	end
	Pz.log({ ev = "leave_recover", st = Pz.call(p, "getCurrentStateName") })
	return false
end

-- (a) a weapon of condition 1 swung at fresh zombies until it breaks
local function breakRun(label, name, both, maxSwings)
	settle() clear()
	local item = equip(name, both, 1)
	aim_east()
	local broke = nil
	for i = 1, maxSwings do
		Pz.call(p:getStats(), "set", CharacterStat.ENDURANCE, 1.0)
		recover()
		local z = zombieAt(1.0)
		Pz.wait(10)
		evs = {}
		click()
		Pz.wait(90)
		local cond = Pz.call(item, "getCondition")
		Pz.log({ ev = "leave_swing", label = label, i = i, cond = cond, hands = hands(), inv = count(p:getInventory()), events = table.concat(evs, " ") })
		if z then M.removeZombie(z) Pz.track({}) end
		if cond == nil or cond <= 0 or ty(p:getPrimaryHandItem()) ~= name then broke = i break end
	end
	Pz.wait(120)
	Pz.log({ ev = "leave_end", label = label, brokeAtSwing = broke, hands = hands(), inv = count(p:getInventory()), cond = Pz.call(item, "getCondition") })
	Pz.key("ctrl", false)
end

-- (b) a weapon of condition 0 pressed at a zombie
local function brokenPress(label, name, both, loaded)
	settle() clear()
	local item = equip(name, both, 0)
	if loaded then pcall(function() item:setCurrentAmmoCount(item:getMaxAmmo()) end) end
	local spare = instanceItem(name == "Base.Pistol" and "Base.Hammer" or "Base.BaseballBat")
	p:getInventory():AddItem(spare)
	-- when does a broken weapon leave the hands: read before the aim key, then with it
	Pz.log({ ev = "leave_broken_hands", label = label, step = "set", hands = hands() })
	Pz.wait(30)
	Pz.log({ ev = "leave_broken_hands", label = label, step = "after_30_updates_no_aim", hands = hands() })
	Pz.wait(90)
	Pz.log({ ev = "leave_broken_hands", label = label, step = "after_120_updates_no_aim", hands = hands() })
	aim_east()
	Pz.log({ ev = "leave_broken_hands", label = label, step = "after_aim", hands = hands() })
	local z = zombieAt(1.0)
	Pz.wait(10)
	evs = {}
	local h0 = hands()
	click()
	Pz.wait(90)
	Pz.log({ ev = "leave_broken_press", label = label, before = h0, after = hands(), inv = count(p:getInventory()), cond = Pz.call(item, "getCondition"), events = table.concat(evs, " ") })
	click()
	Pz.wait(60)
	Pz.log({ ev = "leave_broken_press2", label = label, after = hands(), inv = count(p:getInventory()), events = table.concat(evs, " ") })
	if z then M.removeZombie(z) Pz.track({}) end
	Pz.key("ctrl", false)
end

-- (c) two cocktails and a lighter
local function cocktails()
	settle() clear()
	local a, b = instanceItem("Base.Molotov"), instanceItem("Base.Molotov")
	local lighter = instanceItem("Base.Lighter")
	for _, it in ipairs({ a, b, lighter }) do p:getInventory():AddItem(it) end
	Pz.call(p, "setPrimaryHandItem", a)
	Pz.call(p, "setSecondaryHandItem", lighter)
	aim_east()
	Pz.log({ ev = "leave_cocktail", step = "start", hands = hands(), inv = count(p:getInventory()) })
	for i = 1, 3 do
		evs = {}
		click()
		Pz.wait(150)
		Pz.log({ ev = "leave_cocktail", step = "after_click_" .. i, hands = hands(), inv = count(p:getInventory()), events = table.concat(evs, " ") })
	end
	Pz.key("ctrl", false)
end

-- (d) a zombie attacks the player who holds a weapon in each hand
local function attacked()
	settle() clear()
	Pz.noGod = true     -- the mod sets god mode at every update unless told not to
	Pz.call(p, "setGodMod", false)
	pcall(function() p:getBodyDamage():RestoreToFullHealth() end)
	local bat, ham = instanceItem("Base.BaseballBat"), instanceItem("Base.Hammer")
	p:getInventory():AddItem(bat) p:getInventory():AddItem(ham)
	Pz.call(p, "setPrimaryHandItem", bat)
	Pz.call(p, "setSecondaryHandItem", ham)
	local f = p:getForwardDirection()
	local z = Pz.addZombie(p:getX() + 1.2 * f:getX(), p:getY() + 1.2 * f:getY(), 0, "Generic01")
	if z then Pz.track({ z }) end
	if z then pcall(function() z:spotted(p, true) end) pcall(function() z:setTarget(p) end) end
	Pz.log({ ev = "leave_attacked", step = "start", hands = hands(), health = Pz.call(p:getBodyDamage(), "getHealth") })
	for i = 1, 10 do
		Pz.wait(60)
		Pz.log({ ev = "leave_attacked", step = "t" .. i * 60, hands = hands(), health = Pz.call(p:getBodyDamage(), "getHealth"), zst = z and Pz.call(z, "getCurrentStateName") or nil,
			zatt = z and Pz.call(z, "isAttacking") or nil })
		if Pz.call(p, "isDead") then break end
	end
	if z then M.removeZombie(z) Pz.track({}) end
	Pz.noGod = false
	Pz.call(p, "setGodMod", true)
	Pz.wait(30)
end

breakRun("bat_both_cond1", "Base.BaseballBat", true, 80)
breakRun("knife_cond1", "Base.KitchenKnife", false, 60)
breakRun("hammer_cond1", "Base.Hammer", false, 60)
brokenPress("bat_cond0", "Base.BaseballBat", true)
brokenPress("hammer_cond0", "Base.Hammer", false)
brokenPress("pistol_cond0_loaded", "Base.Pistol", false, true)
cocktails()
attacked()
if not Pz.suite then Pz.done() end
