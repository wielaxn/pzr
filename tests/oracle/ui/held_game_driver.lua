-- Driver of the harness tools/parity/held_stockpic/capture_ours.py (queue WPN-6 B5): it plays the creation screens of the client's menu to the loading screen with the
-- Lua's own calls, notes the stages of the game in held_game.log of the cache's Lua folder, and puts the states of tests/oracle/player_motion/held_items.lua into the
-- hands of the played character through the same Lua calls when the harness asks. The harness writes one word at a time into held_cmd.txt of the same folder:
--   play            start the solo game through the screens
--   hideui          hide the interface
--   describe        the description both sides draw: a man, hair Short in dark brown, no beard, skin 0, no body hair (the calls of the stock's held_items.lua); noted `described ...`
--   state NAME      clear hands, worn items, attached items and inventory, then apply the state of that name (the CASES of held_items.lua); noted: `state NAME ok|failed ...`
--   act NAME        clear, then queue the shipped action of that name (eat, drink, pills, read, equip) and pause the game 40 updates later; noted `act_ready NAME`
--   stand           clear everything and let the game run again
--   exit            back to the menu
-- Public Lua API only: the calls are the ones the stock's script makes, so both sides build the same hands.

local COMMAND_FILE = "held_cmd.txt"
local LOG_FILE = "held_game.log"
local POLL_EVERY = 30
local PRESS_EVERY = 20
local PRESSES = 10
local ACTION_UPDATES = 40

local function note(text)
	local writer = getFileWriter(LOG_FILE, true, true)
	writer:write(text .. "\n")
	writer:close()
end

local function command()
	local reader = getFileReader(COMMAND_FILE, false)
	if not reader then return nil end
	local line = reader:readLine()
	reader:close()
	return line
end

local function clear_command()
	local writer = getFileWriter(COMMAND_FILE, true, false)
	writer:write("")
	writer:close()
end

local function start_solo()
	local solo = MainScreen.instance.soloScreen
	ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
	solo:setVisible(true)
	solo:onItemClick(solo.panels[1], 0, 0)
	solo:clickPlay()
end

local function press_next()
	local main = MainScreen.instance
	local function press(screen)
		if screen and screen.getIsVisible and screen:getIsVisible() then
			screen:onOptionMouseDown({ internal = "NEXT" })
			return true
		end
	end
	if press(WorldSelect and WorldSelect.instance) then return end
	if main.sandOptions and main.sandOptions:getIsVisible() then main.sandOptions:onOptionMouseDown({ internal = "PLAY" }) return end
	if press(MapSpawnSelect and MapSpawnSelect.instance) then return end
	if press(main.charCreationProfession) then return end
	press(main.charCreationMain)
end

local state, frames, presses = "menu", 0, 0
note("menu")

Events.OnFETick.Add(function()
	frames = frames + 1
	if state == "menu" and frames % POLL_EVERY == 0 and command() == "play" then
		clear_command()
		start_solo()
		state, presses = "screens", 0
		note("screens")
	elseif state == "screens" and frames % PRESS_EVERY == 0 and presses < PRESSES then
		press_next()
		presses = presses + 1
	end
end)

Events.OnPreMapLoad.Add(function() state = "loading" note("loading") end)
Events.OnSave.Add(function() note("build_done") end)

Events.OnCreatePlayer.Add(function(_, player)
	state, frames = "game", 0
	note(string.format("in_game %.2f %.2f", player:getX(), player:getY()))
end)

local function player() return getSpecificPlayer(0) end

local function give(typeName)
	local it = player():getInventory():AddItem(typeName)
	if not it then note("held_missing " .. typeName) end
	return it
end

local function clear()
	local p = player()
	pcall(function() ISTimedActionQueue.clear(p) end)
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
	pcall(function() p:clearWornItems() end)
	pcall(function() p:getAttachedItems():clear() end)
	pcall(function() p:getInventory():clear() end)
	pcall(function() p:resetModel() end)
	pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(1) end)
end

local function both(it) local p = player() p:setPrimaryHandItem(it) p:setSecondaryHandItem(it) end
local function primary(t) return function() player():setPrimaryHandItem(give(t)) end end
local function twoHanded(t) return function() both(give(t)) end end
local function attach(loc, t) return function()
	local ok, err = pcall(function() player():setAttachedItem(loc, give(t)) end)
	if not ok then note("held_error attach " .. loc .. " " .. tostring(err)) end
end end

local function wearBag(typeName)
	local p = player()
	local b = give(typeName)
	local loc = b:canBeEquipped()
	if loc == nil or loc == "" then loc = b:getBodyLocation() end
	local ok, err = pcall(function() p:setWornItem(loc, b) end)
	if not ok then note("held_error wear " .. tostring(err)) end
	p:resetModel()
end

-- the states of tests/oracle/player_motion/held_items.lua, in the same words
local CASES = {
	bare = function() end,
	knife = primary("Base.KitchenKnife"),
	onehand = primary("Base.Hammer"),
	bat = twoHanded("Base.BaseballBat"),
	bat_one_hand = primary("Base.BaseballBat"),
	heavy = twoHanded("Base.Sledgehammer"),
	spear = twoHanded("Base.SpearCrafted"),
	handgun = primary("Base.Pistol"),
	rifle = twoHanded("Base.HuntingRifle"),
	throw = primary("Base.Molotov"),
	bag_duffel = primary("Base.Bag_DuffelBag"),
	bag_duffel_both = twoHanded("Base.Bag_DuffelBag"),
	bag_school = primary("Base.Bag_Schoolbag"),
	food = primary("Base.Apple"),
	tool_nonweapon = primary("Base.Saw"),
	tool_weapon = primary("Base.Screwdriver"),
	drainable_torch = primary("Base.Torch"),
	petrolcan = twoHanded("Base.PetrolCan"),
	two_items = function() local p = player() p:setPrimaryHandItem(give("Base.Hammer")) p:setSecondaryHandItem(give("Base.KitchenKnife")) end,
	pistol_torch = function() local p = player() p:setPrimaryHandItem(give("Base.Pistol")) p:setSecondaryHandItem(give("Base.Torch")) end,
	secondary_only = function() player():setSecondaryHandItem(give("Base.Hammer")) end,
	attach_holster_right = attach("Holster Right", "Base.Pistol"),
	attach_axe_back = attach("Axe Back", "Base.Axe"),
	attach_belt_hammer = attach("Belt Right", "Base.Hammer"),
	attach_rifle_back = attach("Rifle On Back", "Base.HuntingRifle"),
	worn_bag_back = function() wearBag("Base.Bag_Schoolbag") end,
	worn_bag_and_held_bag = function() local p = player() wearBag("Base.Bag_Schoolbag") p:setPrimaryHandItem(give("Base.Bag_DuffelBag")) p:resetModel() end,
	paint_primary = primary("Base.PaintBlack"),
	paint_both = twoHanded("Base.PaintBlack"),
	concrete_primary = primary("Base.BucketConcreteFull"),
	bucket_empty_primary = primary("Base.BucketEmpty"),
	paint_and_hammer = function() local p = player() p:setPrimaryHandItem(give("Base.PaintBlack")) p:setSecondaryHandItem(give("Base.Hammer")) end,
	worn_alice_and_held_rifle = function() local p = player() wearBag("Base.Bag_ALICEpack") local r = give("Base.HuntingRifle") p:setPrimaryHandItem(r) p:setSecondaryHandItem(r) p:resetModel() end,
}

-- the actions of the stock's ACTIONS list (held_items.lua), queued through the shipped classes
local ACTIONS = {
	act_eat_apple = function(p) return ISEatFoodAction:new(p, give("Base.Apple"), 1) end,
	act_eat_burger = function(p) return ISEatFoodAction:new(p, give("Base.Burger"), 1) end,
	act_drink_water = function(p)
		local it = give("Base.WaterBottle")
		pcall(function() it:getFluidContainer():addFluid(Fluid.Water, 1.0) end)
		return ISDrinkFluidAction:new(p, it, 1)
	end,
	act_pills = function(p) return ISTakePillAction:new(p, give("Base.PillsBeta"), 150) end,
	act_read_book = function(p) return ISReadABook:new(p, give("Base.Book"), 150) end,
	act_equip_bat = function(p) return ISEquipWeaponAction:new(p, give("Base.BaseballBat"), 50, true, true) end,
}

local pose_wait = 0
local pose_name = ""

Events.OnTick.Add(function()
	if pose_wait > 0 then
		pose_wait = pose_wait - 1
		if pose_wait == 0 then
			local ok = pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(0) end)
			note((ok and "act_ready " or "act_ready_not_paused ") .. pose_name)
		end
	end
end)

local function set_state(name)
	clear()
	local make = CASES[name]
	if not make then note("state " .. name .. " failed unknown") return end
	local ok, err = pcall(make)
	pcall(function() player():resetModel() end)
	note("state " .. name .. (ok and " ok" or (" failed " .. tostring(err))))
end

local function describe()
	local p = player()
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
	note("described female=" .. g(function() return p:isFemale() end) .. " hair=" .. g(function() return hv:getHairModel() end) .. " beard=" .. g(function() return hv:getBeardModel() end)
		.. " skin=" .. g(function() return hv:getSkinTextureIndex() end) .. " bodyhair=" .. g(function() return hv:getBodyHairIndex() end))
end

local function act(name)
	clear()
	local make = ACTIONS[name]
	if not make then note("act_unknown " .. name) return end
	local ok, err = pcall(function() ISTimedActionQueue.add(make(player())) end)
	if not ok then note("act_failed " .. name .. " " .. tostring(err)) end
	pose_name, pose_wait = name, ACTION_UPDATES
end

Events.OnTickEvenPaused.Add(function()
	frames = frames + 1
	if state ~= "game" or frames % POLL_EVERY ~= 0 then return end
	local word = command()
	if not word or word == "" then return end
	clear_command()
	if word == "exit" then note("exit") getCore():exitToMenu() return end
	if word == "hideui" then
		pcall(function() UIManager.setVisibleAllUI(false) end)
		local ok, ui = pcall(UIManager.getUI)
		if ok and ui then for i = 0, ui:size() - 1 do pcall(function() ui:get(i):setVisible(false) end) end end
		note("ui_hidden")
		return
	end
	if word == "describe" then describe() return end
	if word == "stand" then clear() note("stood") return end
	local name = word:match("^state (%S+)$")
	if name then set_state(name) return end
	name = word:match("^act (%S+)$")
	if name then act(name) return end
	note("unknown_command " .. word)
end)
