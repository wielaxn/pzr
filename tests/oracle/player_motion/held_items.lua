-- Held and attached items on the stock character (spec/sim/held-items.md; queue ANIM-HELD): for every item kind of the list the character stands on the
-- gravel road, the item is put into the hands (or attached, or worn) through the Lua calls of the game, and after the model settled the script logs the
-- animation variables the hand items set (Weapon, RightHandMask, LeftHandMask, rangedWeapon, ...), the animation tracks, takes a picture of the frame with the
-- player and one with the player hidden (the pair is an exact mask of the body on any scenery, the method of tools/parity/wear_stockpic), in two facings
-- (SE and NW, so that back and holster items show), then walks, runs and sprints 40 updates each and logs the locomotion tracks. One row per update for the
-- first 60 updates after the item was put in (the blend into the stance). No sound: tools/oracle/client_motion.py silences the client. Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label held_items --script tests/oracle/player_motion/held_items.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local START = { 10690.5, 9377.5, 0 }
local SIDE = 0.70710678
local FACINGS = { SE = { 0.7071, 0.7071 }, NW = { -0.7071, -0.7071 } }
local FACING_ORDER = { "SE", "NW" }

local function hideUi()
	pcall(function() UIManager.setVisibleAllUI(false) end)
	pcall(function() p:setShowTag(false) p:setShowAdminTag(false) end)
	local ok, ui = pcall(UIManager.getUI)
	if ok and ui then for i = 0, ui:size() - 1 do pcall(function() ui:get(i):setVisible(false) end) end end
end

local function hidePlayer(hidden)
	pcall(function() p:setGhostMode(hidden) end)
	pcall(function() p:setInvisible(hidden) end)
	pcall(function() p:setAlphaAndTarget(hidden and 0.0 or 1.0) end)
	pcall(function() p:setAlphaAndTarget(0, hidden and 0.0 or 1.0) end)
end

local function tracks()
	local out = {}
	for layer = 0, 3 do
		for ti = 0, 11 do
			local name = Pz.call(p, "dbgGetAnimTrackName", layer, ti)
			if name == nil or name == "" then break end
			local w = Pz.call(p, "dbgGetAnimTrackWeight", layer, ti)
			if w and w > 0.001 then out[#out + 1] = { layer, name, Pz.call(p, "dbgGetAnimTrackTime", layer, ti), w } end
		end
	end
	return out
end

local VARS = { "Weapon", "RightHandMask", "LeftHandMask", "hideEquippedHandR", "hideEquippedHandL", "rangedWeapon", "Ext", "aim", "isMoving", "isRunning",
	"isSprinting", "PerformingAction", "canShoveWPrimary", "canShoveWSecondary" }
local function variables()
	local out = {}
	for _, v in ipairs(VARS) do
		local x = Pz.call(p, "getVariableString", v)
		if x ~= nil and x ~= "" then out[v] = x end
	end
	return out
end

-- the boolean variables read as booleans too (sim.held.shove.001: the two punch flags of the hands)
local BOOLS = { "canShoveWPrimary", "canShoveWSecondary", "rangedWeapon" }
local function booleans()
	local out = {}
	for _, v in ipairs(BOOLS) do out[v] = Pz.call(p, "getVariableBoolean", v) end
	return out
end

local function itemInfo(it)
	if not it then return nil end
	local r = { type = Pz.call(it, "getFullType"), two = Pz.call(it, "isTwoHandWeapon"), swing = Pz.call(it, "getSwingAnim"), ranged = Pz.call(it, "isRanged"),
		static = Pz.call(it, "getStaticModel"), cat = Pz.call(it, "getCategory") }
	return r
end

local function state(tag, i)
	Pz.log({ ev = "held_u", tag = tag, i = i, an = Pz.call(p, "getAnimationStateName"), st = Pz.call(p, "getCurrentStateName"), vs = variables(), vb = booleans(), tr = tracks(),
		x = p:getX(), y = p:getY() })
end

local function clear()
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
	pcall(function() p:clearWornItems() end)
	pcall(function() p:getAttachedItems():clear() end)
	pcall(function() p:getInventory():clear() end)
	pcall(function() p:resetModel() end)
	Pz.wait(2)
end

local function place(facing)
	Pz.tpHold(START[1], START[2], START[3], 60)
	p:setX(START[1]) p:setY(START[2])
	local f = FACINGS[facing]
	Pz.call(p, "setForwardDirection", Vector2.new(f[1], f[2]))
	Pz.call(getCore(), "setToggleToRun", true)         -- the run flag of the auto-walk needs the toggle option (as replay.lua)
	Pz.wait(30)
end

local function give(typeName)
	local it = p:getInventory():AddItem(typeName)
	if not it then Pz.log({ ev = "held_missing", type = typeName }) end
	return it
end

local function snap(tag)
	tag = tag .. (Pz.heldTagSuffix or "")
	Pz.shot(tag)
	hidePlayer(true)
	Pz.wait(4)
	Pz.shot(tag .. "_bg")
	hidePlayer(false)
	Pz.wait(4)
end

local function walkRows(tag, gait)
	local rate = gait == "walk" and 1.95 or 2.0
	for i = 1, 40 do
		Pz.call(p, "setAutoWalk", true)
		Pz.call(p, "setAutoWalkDirection", Vector2.new(rate * SIDE, rate * SIDE))
		Pz.call(p, "setForceRun", gait ~= "walk")
		Pz.call(p, "setForceSprint", gait == "sprint")
		Pz.wait(1)
		if i % 10 == 0 then
			Pz.log({ ev = "held_gait", tag = tag, gait = gait, i = i, an = Pz.call(p, "getAnimationStateName"), vs = variables(), tr = tracks(),
				x = p:getX(), y = p:getY() })
		end
	end
	Pz.call(p, "setAutoWalk", false) Pz.call(p, "setForceRun", false) Pz.call(p, "setForceSprint", false)
	Pz.wait(40)
end

-- one state: set(), then rows for the blend, then the pictures in both facings, then the gaits
local function runState(tag, set)
	clear()
	place("SE")
	Pz.log({ ev = "held_case", tag = tag })
	set()
	Pz.log({ ev = "held_info", tag = tag, primary = itemInfo(p:getPrimaryHandItem()), secondary = itemInfo(p:getSecondaryHandItem()),
		same = (p:getPrimaryHandItem() ~= nil and p:getPrimaryHandItem() == p:getSecondaryHandItem()) })
	for i = 1, 60 do Pz.wait(1) state(tag, i) end
	Pz.wait(60)
	state(tag, 999)
	for _, f in ipairs(FACING_ORDER) do
		if Pz.heldShots == false then break end
		place(f)
		Pz.wait(30)
		snap(tag .. "_" .. f)
	end
	place("SE")
	for _, gait in ipairs(Pz.heldGaits or { "walk", "run", "sprint" }) do
		place("SE")
		walkRows(tag, gait)
	end
end

-- the description both sides draw (the one of tools/parity/wear_stockpic): a man, hair Short in a dark brown, no beard, skin 0, no body hair; the character of a new game is random,
-- so without this the stock's body is a woman in one run and a man in the next, and the body masks of the two sides are not of the same body
local function describe()
	local hv = p:getHumanVisual()
	pcall(function() p:getDescriptor():setFemale(false) end)
	pcall(function() p:setFemale(false) end)
	pcall(function() hv:setHairModel("Short") end)
	pcall(function() hv:setBeardModel("") end)
	pcall(function()
		local c = ImmutableColor.new(0.25, 0.17, 0.1, 1.0)
		hv:setHairColor(c) hv:setNaturalHairColor(c) hv:setBeardColor(c) hv:setNaturalBeardColor(c)
	end)
	pcall(function() hv:setSkinTextureIndex(0) end)
	pcall(function() hv:setBodyHairIndex(-1) end)
	pcall(function() p:clearWornItems() end)
	pcall(function() p:resetModel() end)
	local function g(fn) local ok, v = pcall(fn) return ok and tostring(v) or "n/a" end
	Pz.log({ ev = "held_description", female = g(function() return p:isFemale() end), hair = g(function() return hv:getHairModel() end), beard = g(function() return hv:getBeardModel() end),
		skin = g(function() return hv:getSkinTextureIndex() end), bodyhair = g(function() return hv:getBodyHairIndex() end) })
end

hideUi()
describe()
Pz.wait(30)
-- zoom in to about 0.5 (the body about 250 pixels tall): the scroll step that lowers the zoom value is found by trying one step (the zoom changes over about 30 frames)
local function zoomTo(target)
	for _ = 1, 8 do
		local z0 = getCore():getZoom(0)
		if z0 <= target then break end
		pcall(function() getCore():doZoomScroll(0, -1) end)
		Pz.wait(40)
		if getCore():getZoom(0) > z0 then pcall(function() getCore():doZoomScroll(0, 1) end) Pz.wait(40) end
	end
end
zoomTo(Pz.heldZoom or 0.5)
Pz.log({ ev = "held_zoom", zoom = getCore():getZoom(0) })

local function both(it) p:setPrimaryHandItem(it) p:setSecondaryHandItem(it) end
local function primary(t) return function() p:setPrimaryHandItem(give(t)) end end
local function twoHanded(t) return function() both(give(t)) end end
local function attach(loc, t) return function()
	local ok, err = pcall(function() p:setAttachedItem(loc, give(t)) end)
	if not ok then Pz.log({ ev = "held_error", where = "attach " .. loc, err = tostring(err) }) end
end end

-- a bag is worn at its equip location (the location text of the item's CanBeEquipped field), as the shipped wear action does
local function wearBag(typeName)
	local b = give(typeName)
	local loc = Pz.call(b, "canBeEquipped")
	if loc == nil or loc == "" then loc = Pz.call(b, "getBodyLocation") end
	local ok, err = pcall(function() p:setWornItem(loc, b) end)
	Pz.log({ ev = "held_wear", type = typeName, loc = tostring(loc), ok = ok, err = (not ok) and tostring(err) or nil, worn = p:getWornItems():size() })
	p:resetModel()
end

local CASES = {
	{ "bare", function() end },
	{ "knife", primary("Base.KitchenKnife") },
	{ "onehand", primary("Base.Hammer") },
	{ "bat", twoHanded("Base.BaseballBat") },
	{ "bat_one_hand", primary("Base.BaseballBat") },
	{ "heavy", twoHanded("Base.Sledgehammer") },
	{ "spear", twoHanded("Base.SpearCrafted") },
	{ "handgun", primary("Base.Pistol") },
	{ "rifle", twoHanded("Base.HuntingRifle") },
	{ "throw", primary("Base.Molotov") },
	{ "bag_duffel", primary("Base.Bag_DuffelBag") },
	{ "bag_duffel_both", twoHanded("Base.Bag_DuffelBag") },
	{ "bag_school", primary("Base.Bag_Schoolbag") },
	{ "food", primary("Base.Apple") },
	{ "tool_nonweapon", primary("Base.Saw") },
	{ "tool_weapon", primary("Base.Screwdriver") },
	{ "drainable_torch", primary("Base.Torch") },
	{ "petrolcan", twoHanded("Base.PetrolCan") },
	{ "two_items", function() p:setPrimaryHandItem(give("Base.Hammer")) p:setSecondaryHandItem(give("Base.KitchenKnife")) end },
	{ "pistol_torch", function() p:setPrimaryHandItem(give("Base.Pistol")) p:setSecondaryHandItem(give("Base.Torch")) end },
	{ "secondary_only", function() p:setSecondaryHandItem(give("Base.Hammer")) end },
	{ "attach_holster_right", attach("Holster Right", "Base.Pistol") },
	{ "attach_axe_back", attach("Axe Back", "Base.Axe") },
	{ "attach_belt_hammer", attach("Belt Right", "Base.Hammer") },
	{ "attach_rifle_back", attach("Rifle On Back", "Base.HuntingRifle") },
	{ "worn_bag_back", function() wearBag("Base.Bag_Schoolbag") end },
	{ "worn_bag_and_held_bag", function() wearBag("Base.Bag_Schoolbag") p:setPrimaryHandItem(give("Base.Bag_DuffelBag")) p:resetModel() end },
	-- sim.held.masks.002 and sim.held.shove.001: a paint can and a concrete bucket (the bucket mask tag, no replacement item) and an empty bucket (bucket tag only) in one hand and in both
	{ "paint_primary", primary("Base.PaintBlack") },
	{ "paint_both", twoHanded("Base.PaintBlack") },
	{ "paint_secondary", function() p:setSecondaryHandItem(give("Base.PaintBlack")) end },
	{ "concrete_primary", primary("Base.BucketConcreteFull") },
	{ "concrete_both", twoHanded("Base.BucketConcreteFull") },
	{ "bucket_empty_primary", primary("Base.BucketEmpty") },
	{ "bucket_empty_both", twoHanded("Base.BucketEmpty") },
	{ "paint_and_hammer", function() p:setPrimaryHandItem(give("Base.PaintBlack")) p:setSecondaryHandItem(give("Base.Hammer")) end },
	{ "worn_alice_and_held_rifle", function() wearBag("Base.Bag_ALICEpack") p:setPrimaryHandItem(give("Base.HuntingRifle")) p:setSecondaryHandItem(p:getPrimaryHandItem()) p:resetModel() end },
}
-- WPN-6 (queue): the item an action puts in the hands while it runs (the hand-model override of a timed action): the shipped action is queued with the item in the
-- inventory and the pictures are taken a fixed number of updates into it, then the queue is cleared. One state = one action; the rows are the variables of the first updates.
local function queueAction(make) return function() local ok, err = pcall(make) if not ok then Pz.log({ ev = "held_error", where = "queue action", err = tostring(err) }) end end end
local function actionState(tag, give_fn, make, updates)
	clear()
	place("SE")
	Pz.log({ ev = "held_case", tag = tag })
	local item = give_fn()
	Pz.log({ ev = "held_info", tag = tag, primary = itemInfo(p:getPrimaryHandItem()), secondary = itemInfo(p:getSecondaryHandItem()), same = false, item = itemInfo(item) })
	queueAction(function() ISTimedActionQueue.add(make(item)) end)()
	for i = 1, updates do Pz.wait(1) if i % 10 == 0 then state(tag, i) end end
	for _, f in ipairs(FACING_ORDER) do
		-- the action keeps the character in its place: the facing stays the one it started with, so only the first facing is taken
		snap(tag .. "_" .. f)
		break
	end
	pcall(function() ISTimedActionQueue.clear(p) end)
	Pz.wait(30)
end
local ACTIONS = {
	{ "act_eat_apple", function() return give("Base.Apple") end, function(it) return ISEatFoodAction:new(p, it, 1) end, 40 },
	{ "act_eat_burger", function() return give("Base.Burger") end, function(it) return ISEatFoodAction:new(p, it, 1) end, 40 },
	{ "act_drink_water", function() local it = give("Base.WaterBottle") pcall(function() it:getFluidContainer():addFluid(Fluid.Water, 1.0) end) return it end,
		function(it) return ISDrinkFluidAction:new(p, it, 1) end, 40 },
	{ "act_pills", function() return give("Base.PillsBeta") end, function(it) return ISTakePillAction:new(p, it, 150) end, 40 },
	{ "act_read_book", function() return give("Base.Book") end, function(it) return ISReadABook:new(p, it, 150) end, 40 },
	{ "act_equip_bat", function() return give("Base.BaseballBat") end, function(it) return ISEquipWeaponAction:new(p, it, 50, true, true) end, 20 },
}

for _, c in ipairs(CASES) do
	if not Pz.heldStates or Pz.heldStates[c[1]] then runState(c[1], c[2]) end
end
for _, c in ipairs(ACTIONS) do
	if not Pz.heldStates or Pz.heldStates[c[1]] then actionState(c[1], c[2], c[3], c[4]) end
end
clear()
hidePlayer(false)
if not Pz.suite then Pz.done() end
