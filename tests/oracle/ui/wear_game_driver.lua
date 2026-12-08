-- Driver of the harness tools/parity/client_window/wear_drawn.py: it plays the creation screens of the client's menu to the loading screen with the Lua's own
-- calls, notes the stages of the game in the file wear_game.log of the cache's Lua folder, and puts clothes on and off the played character when the harness asks.
-- The harness writes the word `play`, `wear TYPE` (a new item of that type is worn through the shipped wear action), `takeoff LOCATION` (the item worn at that
-- body location, such as `base:pants`, is taken off through the shipped take-off action) or `exit` into wear_cmd.txt of the same folder; `action_done` is noted when the action queue is empty again.
-- `desat VALUE` holds the climate's desaturation channel at VALUE (tools/parity/char_sharp_colour/capture_ours.py). `goto X Y Z` puts the played character at that place, standing (tools/parity/char_sharp_colour/levels_window.py). The harness tools/parity/wear_stockpic/capture_ours.py also writes `describe KEY=VALUE;...` (the character's description and starting worn list: female, hair, haircolor,
-- beard, skin, bodyhair, worn=TYPE,TYPE; name=SCENE is only written back in the note `description`), `attach SLOT=TYPE` and `detach` (an item attached at a slot of the body, the attached items cleared), `put SPEC` (a new item, TYPE or TYPE#r:g:b, worn: setWornItem at its body location) and `off TYPE` (the worn item of that type, full type
-- or body location is taken off: removeWornItem): the same Lua calls as the stock's screens mod (tools/oracle_mod/client_mods/pzr_screens, scene keys dress, worn, wear and takeoff),
-- so both sides dress the same description in the same way; `dressed WORN` or `dress_failed ...` is noted when the call is done.
-- The client runs this file in each new Lua world (PZR_MENU_DRIVER). Public Lua API only.

local COMMAND_FILE = "wear_cmd.txt"
local LOG_FILE = "wear_game.log"
local POLL_EVERY = 30        -- frames between looks at the command file
local PRESS_EVERY = 20       -- frames between presses of the screens' NEXT button
local PRESSES = 10
local ACTION_TIME = 50       -- the time the wear and take-off actions are given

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

local acting = false

local function wear(kind)
	local player = getSpecificPlayer(0)
	local item = instanceItem(kind)
	player:getInventory():AddItem(item)
	ISTimedActionQueue.add(ISWearClothing:new(player, item, ACTION_TIME))
	acting = true
end

local function take_off(location)
	local player = getSpecificPlayer(0)
	local worn = player:getWornItems()
	for i = 0, worn:size() - 1 do
		if tostring(worn:get(i):getLocation()) == location then
			ISTimedActionQueue.add(ISUnequipAction:new(player, worn:getItemByIndex(i), ACTION_TIME))
			acting = true
			return
		end
	end
	note("takeoff_nothing_worn_at " .. location)
end

-- `act POSE` queues the shipped action of the pose the harness tools/parity/client_window/action_pose_drawn.py pictures and notes `pose_ready` after POSE_UPDATES game
-- updates, when the action's node is at full weight, and pauses the game there; `stand` clears the queue, the hands and the inventory and lets the game run again
local POSE_UPDATES = 60
local pose_wait = 0
local POSES = {
	eat = function(p, give) ISTimedActionQueue.add(ISEatFoodAction:new(p, give("Base.Apple"), 1)) end,
	eat_burger = function(p, give) ISTimedActionQueue.add(ISEatFoodAction:new(p, give("Base.Burger"), 1)) end,
	drink = function(p, give) ISTimedActionQueue.add(ISDrinkFluidAction:new(p, give("Base.WaterBottle"), 1)) end,
	pills = function(p, give) ISTimedActionQueue.add(ISTakePillAction:new(p, give("Base.Pills"))) end,
	equip = function(p, give) ISTimedActionQueue.add(ISEquipWeaponAction:new(p, give("Base.Axe"), 100, true, true)) end,
	wear_hat = function(p, give) ISTimedActionQueue.add(ISWearClothing:new(p, give("Base.Hat_BaseballCap"))) end,
	wear_jacket = function(p, give) ISTimedActionQueue.add(ISWearClothing:new(p, give("Base.Jacket_Black"))) end,
	idle = function() end,
}

local function act(pose)
	local player = getSpecificPlayer(0)
	local function give(kind) return player:getInventory():AddItem(kind) end
	if not POSES[pose] then note("act_unknown " .. pose) return end
	POSES[pose](player, give)
	pose_wait = pose == "wear_hat" and 35 or pose == "wear_jacket" and 35 or POSE_UPDATES
end

local function stand()
	local player = getSpecificPlayer(0)
	pcall(function() ISTimedActionQueue.clear(player) end)
	pcall(function() player:setPrimaryHandItem(nil) player:setSecondaryHandItem(nil) end)
	pcall(function() player:clearWornItems() player:getInventory():clear() end)
	pcall(function() player:resetModel() end)
	pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(1) end)
	note("stood")
end

Events.OnTick.Add(function()
	if pose_wait > 0 then
		pose_wait = pose_wait - 1
		if pose_wait == 0 then
			local ok = pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(0) end)    -- the picture is of the paused frame, as the stock's
			note(ok and "pose_ready" or "pose_ready_not_paused")
		end
	end
end)

local function number3(text)
	local r, g, b = text:match("^([%d%.]+),([%d%.]+),([%d%.]+)$")
	return tonumber(r), tonumber(g), tonumber(b)
end

local function worn_text(player)
	local worn, entries = player:getWornItems(), {}
	for i = 0, worn:size() - 1 do entries[#entries + 1] = tostring(worn:get(i):getLocation()) .. "=" .. worn:getItemByIndex(i):getFullType() end
	return table.concat(entries, ",")
end

-- the item made as the stock's screens mod makes it (pinnedItem there): TYPE or TYPE#r:g:b, the first base texture and texture choice, the tint white or r, g, b
local function pinned_item(spec)
	local kind, tint = spec:match("^([^#]+)#?(.*)$")
	local item = instanceItem(kind)
	if not item then return nil end
	pcall(function()
		local visual = item:getVisual()
		if visual:getBaseTexture() >= 0 then visual:setBaseTexture(0) end
		if visual:getTextureChoice() >= 0 then visual:setTextureChoice(0) end
		local r, g, b = 1.0, 1.0, 1.0
		if tint ~= "" then r, g, b = tint:match("^([%d%.]+):([%d%.]+):([%d%.]+)$") end
		visual:setTint(ImmutableColor.new(tonumber(r), tonumber(g), tonumber(b), 1.0))
	end)
	return item
end

-- the location a garment is worn at: its body location, or for a bag (no body location, only the place it can be equipped at) that place; the stock's screens mod does the same
local function wear_location(item)
	local location = item:getBodyLocation()
	if location == nil or tostring(location) == "" then location = item:canBeEquipped() end
	return location
end

local function describe(spec)
	local d = {}
	for key, value in spec:gmatch("([%w]+)=([^;]*)") do d[key] = value end
	local player = getSpecificPlayer(0)
	local hv = player:getHumanVisual()
	if d.female ~= nil then
		local female = d.female == "1"
		pcall(function() player:getDescriptor():setFemale(female) end)
		pcall(function() player:setFemale(female) end)
	end
	if d.hair then pcall(function() hv:setHairModel(d.hair) end) end
	if d.beard then pcall(function() hv:setBeardModel(d.beard) end) end
	if d.haircolor then
		local r, g, b = number3(d.haircolor)
		local ok, err = pcall(function() local c = ImmutableColor.new(r, g, b, 1.0) hv:setHairColor(c) hv:setNaturalHairColor(c) hv:setBeardColor(c) hv:setNaturalBeardColor(c) end)
		if not ok then note("hair_colour_not_set " .. tostring(err):gsub("[\r\n]+", " ")) end
	end
	if d.skin then pcall(function() hv:setSkinTextureIndex(tonumber(d.skin)) end) end
	if d.bodyhair then pcall(function() hv:setBodyHairIndex(d.bodyhair == "1" and 0 or -1) end) end
	pcall(function() player:clearWornItems() end)
	for kind in (d.worn or ""):gmatch("[^,]+") do
		local ok, err = pcall(function() local item = pinned_item(kind) player:setWornItem(wear_location(item), item) end)
		if not ok then note("dress_failed " .. kind .. " " .. tostring(err)) end
	end
	pcall(function() player:resetModel() end)
	local function g(fn) local ok, v = pcall(fn) return ok and tostring(v) or "n/a" end
	note(string.format("description scene=%s female=%s hair=%s beard=%s skin=%s bodyhair=%s haircolor=%s", d.name or "", g(function() return player:isFemale() end), g(function() return hv:getHairModel() end),
		g(function() return hv:getBeardModel() end), g(function() return hv:getSkinTextureIndex() end), g(function() return hv:getBodyHairIndex() end),
		g(function() local c = hv:getHairColor() return c:getRedFloat() .. "," .. c:getGreenFloat() .. "," .. c:getBlueFloat() end)))
	note("dressed " .. worn_text(player))
end

local function put_on(kind)
	local player = getSpecificPlayer(0)
	local item = pinned_item(kind)
	player:getInventory():AddItem(item)
	player:setWornItem(wear_location(item), item)
	pcall(function() player:resetModel() end)
	note("dressed " .. worn_text(player))
end

local function put_off(match)
	local player = getSpecificPlayer(0)
	local worn = player:getWornItems()
	for i = 0, worn:size() - 1 do
		local item = worn:getItemByIndex(i)
		if item and (item:getFullType() == match or item:getType() == match or tostring(worn:get(i):getLocation()) == match) then
			player:removeWornItem(item)
			pcall(function() player:resetModel() end)
			note("dressed " .. worn_text(player))
			return
		end
	end
	note("dress_failed nothing worn matches " .. match)
end

-- `attach SLOT=TYPE` attaches a new item of that type at the slot (setAttachedItem; the slot name has spaces written as `_`: Holster_Ankle) and `detach` clears the attached items,
-- the same calls as the stock's screens mod (actions attach and detach); noted as `dressed` with the worn list when done
local function attach_item(arg)
	local slot, kind = arg:match("^([^=]+)=(.+)$")
	local player = getSpecificPlayer(0)
	local ok, err = pcall(function() player:setAttachedItem((slot:gsub("_", " ")), instanceItem(kind)) end)
	if not ok then note("dress_failed attach " .. arg .. " " .. tostring(err)) return end
	note("dressed " .. worn_text(player))
end

local function detach_items()
	local player = getSpecificPlayer(0)
	pcall(function() player:getAttachedItems():clear() end)
	pcall(function() player:resetModel() end)
	note("dressed " .. worn_text(player))
end

local function note_when_done()
	if acting and getSpecificPlayer(0):getCharacterActions():size() == 0 then
		acting = false
		local worn = getSpecificPlayer(0):getWornItems()
		local entries = {}
		for i = 0, worn:size() - 1 do entries[#entries + 1] = tostring(worn:get(i):getLocation()) .. "=" .. worn:getItemByIndex(i):getFullType() end
		note("action_done " .. table.concat(entries, ","))
	end
end

Events.OnTickEvenPaused.Add(function()
	frames = frames + 1
	if state ~= "game" then return end
	note_when_done()
	if frames % POLL_EVERY ~= 0 then return end
	local word = command()
	if word == "exit" then
		clear_command()
		note("exit")
		getCore():exitToMenu()
		return
	end
	local kind = word and word:match("^wear (%S+)$")
	if kind then
		clear_command()
		wear(kind)
		return
	end
	kind = word and word:match("^takeoff (%S+)$")
	if kind then
		clear_command()
		take_off(kind)
		return
	end
	kind = word and word:match("^act (%S+)$")
	if kind then clear_command() act(kind) return end
	if word == "stand" then clear_command() stand() return end
	if word == "hideui" then
		clear_command()
		pcall(function() UIManager.setVisibleAllUI(false) end)
		local hidden = 0
		local ok, ui = pcall(UIManager.getUI)
		if ok and ui then
			for i = 0, ui:size() - 1 do
				if pcall(function() ui:get(i):setVisible(false) end) then hidden = hidden + 1 end
			end
		end
		note("ui_hidden " .. hidden)
		return
	end
	kind = word and word:match("^describe (.*)$")
	if kind then clear_command() describe(kind) return end
	kind = word and word:match("^desat (%S+)$")
	if kind then
		clear_command()
		local set = pcall(function()
			local channel = getClimateManager():getClimateFloat(ClimateManager.FLOAT_DESATURATION)
			channel:setEnableAdmin(true)
			channel:setAdminValue(tonumber(kind))
		end)
		note("desat_set " .. kind .. " " .. tostring(set))
		return
	end
	local gx, gy, gz = (word or ""):match("^goto ([%d%.]+) ([%d%.]+) ([%d%.]+)$")
	if gx then
		clear_command()
		local player = getSpecificPlayer(0)
		local x, y, z = tonumber(gx), tonumber(gy), tonumber(gz)
		local ok, err = pcall(function()
			player:setX(x) player:setY(y) player:setZ(z)
			player:setLx(x) player:setLy(y) player:setLz(z)
		end)
		note(string.format("goto %.2f %.2f %.2f %s", player:getX(), player:getY(), player:getZ(), ok and "ok" or tostring(err)))
		return
	end
	kind = word and word:match("^attach (%S+)$")
	if kind then clear_command() attach_item(kind) return end
	if word == "detach" then clear_command() detach_items() return end
	kind = word and word:match("^put (%S+)$")
	if kind then clear_command() put_on(kind) return end
	kind = word and word:match("^off (%S+)$")
	if kind then clear_command() put_off(kind) end
end)
