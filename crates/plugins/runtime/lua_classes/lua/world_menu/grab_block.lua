-- pzr engine script (written for this project; not game material)
-- The Grab entry and the extended placement entry: the items lying near the pointer (spec/sim/world-container.md WC18, world-interaction.md WI48).
local menu, facts = ...
local helpers = menu.helpers

--- How far from the pointer an item's own screen point may lie, in pixels at zoom 1.
local GRAB_RADIUS = 48
--- A group of items of this weight or more gets the submenu with "Grab one" and "Grab all" only when it holds two.
local HEAVY_WEIGHT = 3

--- The world objects within the radius of the pointer, on the squares of the clicked objects and the squares within one of the pointer's map point.
local function itemsNearPointer(env)
	local f, player, x, y = env.f, env.player, env.x, env.y
	local squares = {}
	for _, square in ipairs(f.squares or {}) do squares[#squares + 1] = square end
	local cell = getCell()
	local mapX = screenToIsoX(env.playerNum, x, y, player:getZ())
	local mapY = screenToIsoY(env.playerNum, x, y, player:getZ())
	for dx = -1, 1 do
		for dy = -1, 1 do
			local square = cell:getGridSquare(math.floor(mapX) + dx, math.floor(mapY) + dy, player:getZ())
			if square then squares[#squares + 1] = square end
		end
	end
	local zoom = getCore():getZoom(env.playerNum)
	local limit = (GRAB_RADIUS / zoom) * (GRAB_RADIUS / zoom)
	local found, seen = {}, {}
	for _, square in ipairs(squares) do
		local objects = square:getWorldObjects()
		for i = 0, objects:size() - 1 do
			local worldItem = objects:get(i)
			if not seen[worldItem] then
				seen[worldItem] = true
				local dx = worldItem:getScreenPosX(env.playerNum) - x
				local dy = worldItem:getScreenPosY(env.playerNum) - y
				if dx * dx + dy * dy <= limit then found[#found + 1] = worldItem end
			end
		end
	end
	return found
end

--- The items grouped by their shown name, in the order each name was first met.
local function groupByName(worldItems)
	local groups, order = {}, {}
	for _, worldItem in ipairs(worldItems) do
		local item = worldItem:getItem()
		if instanceof(item, "Food") then item:updateAge() end
		local name = item:getName()
		if not groups[name] then
			groups[name] = { name = name, items = {} }
			order[#order + 1] = groups[name]
		end
		table.insert(groups[name].items, worldItem)
	end
	return order
end

local function addGroupEntries(env, sub, group)
	local count = #group.items
	local label = count > 1 and (group.name .. " (" .. count .. ")") or group.name
	local worldobjects, playerNum = env.worldobjects, env.playerNum
	local heavy = group.items[1]:getItem():getActualWeight() >= HEAVY_WEIGHT
	if count == 1 or (count == 2 and not heavy) then
		sub:addOption(label, worldobjects, ISWorldObjectContextMenu.onGrabAllWItems, group.items, playerNum)
		return
	end
	local option = sub:addOption(label, nil, nil)
	local grabs = ISContextMenu:getNew(sub)
	sub:addSubMenu(option, grabs)
	grabs:addOption(getText("ContextMenu_Grab_one"), worldobjects, ISWorldObjectContextMenu.onGrabWItem, group.items[1], playerNum)
	if count > 2 then
		grabs:addOption(getText("ContextMenu_Grab_half"), worldobjects, ISWorldObjectContextMenu.onGrabHalfWItems, group.items, playerNum)
	end
	grabs:addOption(getText("ContextMenu_Grab_all"), worldobjects, ISWorldObjectContextMenu.onGrabAllWItems, group.items, playerNum)
end

--- Whether the item can be placed by hand in the world: clothing, a weapon or an item with a model of its own.
local function canBePlaced(item)
	return item:getWorldStaticModel() ~= nil or instanceof(item, "Clothing") or instanceof(item, "HandWeapon")
end

local function addPlacementEntries(env, groups)
	local placeable = {}
	for _, group in ipairs(groups) do
		for _, worldItem in ipairs(group.items) do
			if canBePlaced(worldItem:getItem()) then placeable[#placeable + 1] = worldItem:getItem() end
		end
	end
	if #placeable == 0 then return end
	table.sort(placeable, function(a, b) return a:getName() < b:getName() end)
	local option, sub = helpers.parentEntry(env.context, getText("ContextMenu_ExtendedPlacement"), nil)
	for _, item in ipairs(placeable) do
		sub:addOption(item:getName(), item, ISWorldObjectContextMenu.onExtendedPlacement, env.player)
	end
end

--- Whether a wall lies between the item's square and the player's.
-- pzr:dev D656 only squares next to each other are tested
local function wallBetween(player, worldItem)
	local here = player:getCurrentSquare()
	local there = worldItem:getSquare()
	return here ~= nil and there ~= nil and here ~= there and here:isBlockedTo(there)
end

menu.blocks.grab = function(env)
	local worldItems = itemsNearPointer(env)
	if #worldItems == 0 or wallBetween(env.player, worldItems[1]) then return end
	local groups = groupByName(worldItems)
	local option, sub = helpers.parentEntry(env.context, getText("ContextMenu_Grab"), nil)
	for _, group in ipairs(groups) do addGroupEntries(env, sub, group) end
	addPlacementEntries(env, groups)
end
