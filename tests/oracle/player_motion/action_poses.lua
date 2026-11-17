-- The drawn pose of the character during timed actions on the stock (spec/sim/action-animations.md AA-A, AA-D; queue ANIM-HELD task A): for each action the character
-- stands on the gravel road facing SE or NW, the shipped action is queued, and 60 updates later (the action's node is at full weight) the script logs the animation
-- tracks and takes a picture of the frame with the player and one with the player hidden (the pair is an exact mask of the body on any scenery, the method of
-- tools/parity/wear_stockpic), at zoom 0.5. One session, no sound (tools/oracle/client_motion.py silences the client). Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label action_poses --script tests/oracle/player_motion/action_poses.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local START = { 10690.5, 9377.5, 0 }
local FACINGS = { SE = { 0.7071, 0.7071 }, NW = { -0.7071, -0.7071 } }
local FACING_ORDER = { "SE", "NW" }
local WAIT_UPDATES = 60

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

local function clear()
	pcall(function() ISTimedActionQueue.clear(p) end)
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
	pcall(function() p:clearWornItems() end)
	pcall(function() p:getInventory():clear() end)
	pcall(function() p:getBodyDamage():RestoreToFullHealth() end)
	pcall(function() p:resetModel() end)
	Pz.wait(2)
end

local function place(facing)
	Pz.tpHold(START[1], START[2], START[3], 60)
	p:setX(START[1]) p:setY(START[2])
	local f = FACINGS[facing]
	Pz.call(p, "setForwardDirection", Vector2.new(f[1], f[2]))
	Pz.wait(30)
end

local function snap(tag)
	Pz.shot(tag)
	hidePlayer(true)
	Pz.wait(4)
	Pz.shot(tag .. "_bg")
	hidePlayer(false)
	Pz.wait(4)
end

hideUi()
local function zoomTo(target)
	for _ = 1, 8 do
		local z0 = getCore():getZoom(0)
		if z0 <= target then break end
		pcall(function() getCore():doZoomScroll(0, -1) end)
		Pz.wait(40)
		if getCore():getZoom(0) > z0 then pcall(function() getCore():doZoomScroll(0, 1) end) Pz.wait(40) end
	end
end
zoomTo(0.5)
Pz.log({ ev = "pose_zoom", zoom = getCore():getZoom(0) })

-- the description of tools/oracle/screen_scenes/make_wear_scenes.py (a man, short hair of the colour our game starts with, skin 0, no body hair), set through the same
-- Lua calls as the driver of our side (tests/oracle/ui/wear_game_driver.lua, `describe`), so that both sides draw the same person
local function describe()
	local hv = p:getHumanVisual()
	pcall(function() p:getDescriptor():setFemale(false) end)
	pcall(function() p:setFemale(false) end)
	pcall(function() hv:setHairModel("Short") end)
	pcall(function() hv:setBeardModel("") end)
	pcall(function()
		local c = ImmutableColor.new(0.6509804, 0.6431373, 0.6235294, 1.0)
		hv:setHairColor(c) hv:setNaturalHairColor(c) hv:setBeardColor(c) hv:setNaturalBeardColor(c)
	end)
	pcall(function() hv:setSkinTextureIndex(0) end)
	pcall(function() hv:setBodyHairIndex(-1) end)
	pcall(function() p:clearWornItems() end)
	pcall(function() p:resetModel() end)
	Pz.wait(4)
	Pz.log({ ev = "pose_described", female = tostring(p:isFemale()), hair = tostring(hv:getHairModel()), skin = tostring(hv:getSkinTextureIndex()) })
end
describe()

local function give(typeName) return p:getInventory():AddItem(typeName) end

local POSES = {
	{ "idle", function() end },
	{ "eat", function() ISTimedActionQueue.add(ISEatFoodAction:new(p, give("Base.Apple"), 1)) end },
	{ "eat_burger", function() ISTimedActionQueue.add(ISEatFoodAction:new(p, give("Base.Burger"), 1)) end },
	{ "drink", function() ISTimedActionQueue.add(ISDrinkFluidAction:new(p, give("Base.WaterBottle"), 1)) end },
	{ "pills", function() ISTimedActionQueue.add(ISTakePillAction:new(p, give("Base.Pills"))) end },
	{ "equip", function() ISTimedActionQueue.add(ISEquipWeaponAction:new(p, give("Base.Axe"), 100, true, true)) end },
	{ "wear_hat", function() ISTimedActionQueue.add(ISWearClothing:new(p, give("Base.Hat_BaseballCap"))) end, 35 },
	{ "wear_jacket", function() ISTimedActionQueue.add(ISWearClothing:new(p, give("Base.Jacket_Black"))) end, 35 },
}

for _, pose in ipairs(POSES) do
	for _, facing in ipairs(FACING_ORDER) do
		local tag = "pose_" .. pose[1] .. "_" .. facing
		clear()
		place(facing)
		Pz.log({ ev = "pose_case", tag = tag })
		pose[2]()
		Pz.wait(pose[3] or WAIT_UPDATES)
		Pz.log({ ev = "pose_state", tag = tag, perf = Pz.call(p, "getVariableString", "PerformingAction"), doing = ISTimedActionQueue.isPlayerDoingAction(p),
			an = Pz.call(p, "getAnimationStateName"), tr = tracks() })
		snap(tag)
		clear()
	end
end
if not Pz.suite then Pz.done() end
