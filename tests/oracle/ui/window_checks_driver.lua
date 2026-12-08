-- Driver of the harness tools/parity/client_window/window_checks.py (harness author, 2026-11-17): it plays the creation screens of the client's menu to the game with the Lua's own calls, notes the stages in
-- window_checks.log of the cache's Lua folder and answers the harness's commands in window_checks_cmd.txt of the same folder (one line, then cleared). Public Lua API only.
--   play                       start the game
--   stand_at X Y               the character stands at the world place X,Y (the character window is shut); notes `stood`
--   zoom_state                 notes `zoom_state ZOOM`
--   time_of_day H              sets the hour
--   scene TX TY AX AY          the container of the square TX,TY is the scene's container, the character is put on AX,AY; notes `scene TYPE SPRITE` or `scene_missing`
--   loot_open | loot_hide      shows the loot window pinned / hides it with setVisible(false)
--   buttons                    notes `buttons N` and one `button I TYPE X Y W H SELECTED SQUARE` per container button of the loot window
--   flags                      notes `flags highlighted colour outline attached packed page-has-it` of the scene's container
--   page_buttons               notes the loot page's own buttons: `pbtn NAME X Y W H VISIBLE`, and `page visible collapsed pinned`
--   outline_option 0|1         the container-outline option
--   outlines R 0|1             an outline (the option colour, attached off) by hand on every container, door and window within R squares of the character; notes `outlines N`
--   fog V                      the climate's fog intensity by the admin value V (0 off, 0.5, 1 full); notes `fog 0|1 OK`
--   ground                     notes `ground X Y` for the middle of a block of 17 by 17 free grass squares near the character (`ground_best` when none is all free), or `ground_missing`
--   square X Y                 notes `square X Y outside free room objects` of one square
--   frames_reset | frames_report   the wall-clock gaps of the render and tick events since the reset: `frames EVENT n secs mean p50 p95 p99 max over33` in milliseconds
--   zombies                    notes `zombies N PX PY` (the character's place) and one `zombie I X Y DEAD STATE` per zombie of the cell
--   give TYPE [COND]           an item into the inventory; notes `gave ID TYPE COND`
--   hold ID primary|secondary|both|none     puts the item in the hand(s) by the player's setters; notes the hands
--   hands                      notes `hands primary=TYPE:COND secondary=TYPE:COND`
--   wear_back ID               the bag on the back; notes `worn_back TYPE`
--   inventory_open             shows the inventory page pinned; notes `inventory_open`
--   rows                       notes `rows N` and one `row I Y KIND NAME` per row of the inventory list (Y: the pixel row of its middle)
--   menu_state                 notes `menu NAME|NAME...` for the world menu on the screen and one `menu_opt I NAME X Y` for each top entry
--   door_key                   the nearest door to the character gets key id 4242 and a key of that id goes in the inventory; notes `door_key DX DY SX SY`
--   door_key_for X Y ID        the door of the square X,Y gets key id ID and a key of that id goes in the inventory; notes `door_key_for X Y PX PY id=ITEM`
--   door_flags R               notes `door_flags N` and one `door_flag X Y KEYID HIGHLIGHTED COLOUR PX PY` (the pixel the door stands at, estimated) for every door within R squares
--   tree                       notes `tree X Y SX SY` for the nearest tree
--   screen X Y Z               notes `screen SX SY` of a world place
--   pixel X Y Z                notes `pixel PX PY`: where the world place is on the window (from the character's place and the middle of the window)
--   exec LUA                   runs one line of Lua, notes `exec RESULT` or `exec_error TEXT`
local COMMAND_FILE = "window_checks_cmd.txt"
local LOG_FILE = "window_checks.log"
local POLL_EVERY = 20
local PRESS_EVERY = 20
local PRESSES = 10
local FREE_BLOCK = 8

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
local container = nil
local items = {}
local item_count = 0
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

local FRAME_EVENTS = { "OnPostUIDraw", "OnPreUIDraw", "OnRenderTick", "OnTickEvenPaused", "OnTick", "OnPostRender" }
local stamps = {}

local function hook_frame_events()
	if not getTimestampMs then note("frames_unavailable no getTimestampMs") return end
	for _, name in ipairs(FRAME_EVENTS) do
		local event = Events[name]
		if event and event.Add then
			stamps[name] = {}
			event.Add(function() local t = stamps[name] t[#t + 1] = getTimestampMs() end)
		end
	end
end
hook_frame_events()

local function frames_reset()
	for name in pairs(stamps) do stamps[name] = {} end
	note("frames_reset")
end

local function percentile(sorted, share)
	return sorted[math.max(1, math.floor(share * #sorted + 0.5))]
end

local function frames_report()
	for _, name in ipairs(FRAME_EVENTS) do
		local t = stamps[name]
		if t and #t > 2 then
			local gaps = {}
			for i = 2, #t do gaps[#gaps + 1] = t[i] - t[i - 1] end
			table.sort(gaps)
			local sum = 0
			for _, g in ipairs(gaps) do sum = sum + g end
			note(string.format("frames %s n=%d secs=%.2f mean=%.2f p50=%s p95=%s p99=%s max=%s over33=%d", name, #t, (t[#t] - t[1]) / 1000, sum / #gaps, percentile(gaps, 0.5), percentile(gaps, 0.95), percentile(gaps, 0.99), gaps[#gaps], (function() local n = 0 for _, g in ipairs(gaps) do if g > 33 then n = n + 1 end end return n end)()))
		else
			note("frames " .. name .. " none")
		end
	end
	note("frames_done")
end

local function shut_character_window()
	local ui = UIManager.getUI()
	for i = 0, ui:size() - 1 do
		local t = ui:get(i):getTable()
		if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
	end
end

local function stand_at(x, y)
	local player = getSpecificPlayer(0)
	player:setX(x)
	player:setY(y)
	if player.setLx then player:setLx(x) player:setLy(y) end
end

local function container_at(tx, ty)
	local square = getCell():getGridSquare(tx, ty, 0)
	if not square then return nil end
	local objects = square:getObjects()
	for i = 0, objects:size() - 1 do
		local o = objects:get(i)
		if o:getContainerCount() > 0 and not instanceof(o, "IsoWorldInventoryObject") then return o end
	end
end

local function set_scene(tx, ty, ax, ay)
	stand_at(ax + 0.5, ay + 0.5)
	shut_character_window()
	container = container_at(tx, ty)
	if not container then note("scene_missing") return end
	note(string.format("scene %s %s", tostring(container:getContainer():getType()), tostring(container:getSpriteName())))
end

local function loot_open()
	local page = getPlayerLoot(0)
	page:setVisible(true)
	page:setPinned()
	page:refreshBackpacks()
	note("loot_open")
end

local function buttons()
	local page = getPlayerLoot(0)
	local list = page.backpacks or {}
	note("buttons " .. #list)
	for i, b in ipairs(list) do
		local inv = b.inventory
		local selected = (page.inventory == inv) and 1 or 0
		local parent = inv and inv:getParent()
		local square = parent and parent.getSquare and parent:getSquare()
		note(string.format("button %d %s %.0f %.0f %d %d %d %s", i, tostring(inv and inv:getType()), b:getAbsoluteX() + b:getWidth() / 2, b:getAbsoluteY() + b:getHeight() / 2,
			b:getWidth(), b:getHeight(), selected, square and (square:getX() .. "," .. square:getY()) or "-"))
	end
end

local function flags()
	if not container then note("flags none") return end
	local page = getPlayerLoot(0)
	note(string.format("flags %s %s %s %s %s %s", tostring(container:isHighlighted(0)), tostring(container:getHighlightColor(0)), tostring(container:isOutlineHighlight(0)),
		tostring(container:isOutlineHlAttached(0)), tostring(container:getOutlineHighlightCol(0)), tostring(page.inventory ~= nil and page.inventory:getParent() == container)))
end

local function page_buttons()
	local page = getPlayerLoot(0)
	for _, name in ipairs({ "closeButton", "infoButton", "collapseButton", "pinButton", "lockButton", "removeAllButton" }) do
		local b = page[name]
		if b then
			note(string.format("pbtn %s %.0f %.0f %d %d %s", name, b:getAbsoluteX() + b:getWidth() / 2, b:getAbsoluteY() + b:getHeight() / 2, b:getWidth(), b:getHeight(), tostring(b:isVisible())))
		else
			note("pbtn " .. name .. " none")
		end
	end
	note(string.format("page visible=%s collapsed=%s pin=%s x=%.0f y=%.0f w=%d h=%d", tostring(page:isVisible()), tostring(page.isCollapsed), tostring(page.pin), page:getAbsoluteX(), page:getAbsoluteY(), page:getWidth(), page:getHeight()))
end

local function each_target(radius, fn)
	local player = getSpecificPlayer(0)
	local cx, cy = math.floor(player:getX()), math.floor(player:getY())
	for dx = -radius, radius do
		for dy = -radius, radius do
			local sq = getCell():getGridSquare(cx + dx, cy + dy, 0)
			if sq then
				local objects = sq:getObjects()
				for i = 0, objects:size() - 1 do
					local o = objects:get(i)
					local kind
					if instanceof(o, "IsoWindow") then kind = "window"
					elseif instanceof(o, "IsoDoor") then kind = "door"
					elseif o:getContainerCount() > 0 and not instanceof(o, "IsoWorldInventoryObject") and not instanceof(o, "BaseVehicle") then kind = "container" end
					if kind then fn(o, kind, sq) end
				end
			end
		end
	end
end

local function outlines(radius, on)
	local colour = getCore():getObjectHighlitedColor()
	local n = 0
	each_target(radius, function(o)
		o:setOutlineHighlightCol(0, colour:getR(), colour:getG(), colour:getB(), 1.0)
		o:setOutlineHighlight(0, on)
		o:setOutlineHlAttached(0, false)
		n = n + 1
	end)
	note("outlines " .. n)
end

local function fog(value)
	local on = value > 0
	local ok = pcall(function()
		local f = getClimateManager():getClimateFloat(ClimateManager.FLOAT_FOG_INTENSITY)
		f:setEnableAdmin(on)
		if on then f:setAdminValue(value) end
	end)
	note(string.format("fog %d %s", on and 1 or 0, tostring(ok)))
end

local function open_grass(x, y)
	local sq = getCell():getGridSquare(x, y, 0)
	if not sq then return false end
	local objects = sq:getObjects()
	if objects:size() == 0 or objects:size() > 3 then return false end
	local floor = objects:get(0):getSpriteName() or ""
	if not (floor:find("blends_natural", 1, true) or floor:find("grass", 1, true)) then return false end
	for i = 1, objects:size() - 1 do
		local name = objects:get(i):getSpriteName() or ""
		if not (name:find("grass", 1, true) or name:find("vegetation", 1, true)) then return false end
	end
	return sq:isFree(false)
end

local function ground()
	local player = getSpecificPlayer(0)
	local px, py = math.floor(player:getX()), math.floor(player:getY())
	local best, best_score = nil, -1
	for radius = 0, 48, 3 do
		for dx = -radius, radius, 3 do
			for dy = -radius, radius, 3 do
				if math.max(math.abs(dx), math.abs(dy)) == radius then
					local cx, cy = px + dx, py + dy
					local score, total = 0, 0
					for bx = -FREE_BLOCK, FREE_BLOCK, 2 do
						for by = -FREE_BLOCK, FREE_BLOCK, 2 do
							total = total + 1
							if open_grass(cx + bx, cy + by) then score = score + 1 end
						end
					end
					if score == total then note(string.format("ground %d %d %d/%d", cx, cy, score, total)) return end
					if score > best_score then best, best_score = { cx, cy, total }, score end
				end
			end
		end
	end
	if best then note(string.format("ground_best %d %d %d/%d", best[1], best[2], best_score, best[3])) else note("ground_missing") end
end

local function square_facts(x, y)
	local sq = getCell():getGridSquare(x, y, 0)
	if not sq then note("square none") return end
	local names = {}
	local objects = sq:getObjects()
	for i = 0, objects:size() - 1 do names[#names + 1] = tostring(objects:get(i):getSpriteName()) end
	note(string.format("square %d %d outside=%s free=%s room=%s objects=%s", x, y, tostring(sq:isOutside()), tostring(sq:isFree(false)), tostring(sq:getRoom()), table.concat(names, ",")))
end

local function zombies()
	local list = getCell():getZombieList()
	local player = getSpecificPlayer(0)
	note(string.format("zombies %d %.3f %.3f", list:size(), player:getX(), player:getY()))
	for i = 0, list:size() - 1 do
		local z = list:get(i)
		note(string.format("zombie %d %.3f %.3f %s %s", i, z:getX(), z:getY(), tostring(z:isDead()), tostring(z.getCurrentStateName and z:getCurrentStateName() or "?")))
	end
end

local function hands()
	local p = getSpecificPlayer(0)
	local function d(i) return i and (i:getType() .. ":" .. tostring(i:getCondition())) or "none" end
	note(string.format("hands primary=%s secondary=%s", d(p:getPrimaryHandItem()), d(p:getSecondaryHandItem())))
end

local function give(kind, cond)
	local item = getSpecificPlayer(0):getInventory():AddItem(kind)
	if not item then note("gave none " .. kind) return end
	if cond then item:setCondition(tonumber(cond)) end
	item_count = item_count + 1
	items[item_count] = item
	note(string.format("gave %d %s %s", item_count, kind, tostring(item:getCondition())))
end

local function hold(id, which)
	local p = getSpecificPlayer(0)
	local item = id ~= "-" and items[tonumber(id)] or nil
	if which == "primary" or which == "both" or which == "none" then p:setPrimaryHandItem(item) end
	if which == "secondary" or which == "both" or which == "none" then p:setSecondaryHandItem(item) end
	hands()
end

local function wear_back(id)
	local p = getSpecificPlayer(0)
	local item = items[tonumber(id)]
	p:setClothingItem_Back(item)
	triggerEvent("OnClothingUpdated", p)
	note("worn_back " .. tostring(item:getType()))
end

local function inventory_open()
	local page = getPlayerInventory(0)
	page:setVisible(true)
	page:setPinned()
	page:refreshBackpacks()
	note("inventory_open")
end

local function rows()
	local pane = getPlayerInventory(0).inventoryPane
	local list = pane.itemslist or {}
	note("rows " .. #list)
	for i, entry in ipairs(list) do
		local first = entry.items and entry.items[1]
		local y = pane:getAbsoluteY() + (pane.headerHgt or 0) + (i - 1) * pane.itemHgt + pane.itemHgt / 2 + (pane:getYScroll() or 0)
		note(string.format("row %d %.0f %s %s", i, y, entry.cat and "category" or "item", tostring(entry.name or (first and first:getName()) or "?")))
	end
	note(string.format("pane %.0f %.0f %d %d headerHgt=%s itemHgt=%s", pane:getAbsoluteX(), pane:getAbsoluteY(), pane:getWidth(), pane:getHeight(), tostring(pane.headerHgt), tostring(pane.itemHgt)))
end

local function names(menu, depth)
	local out = {}
	for i = 1, (menu.numOptions or 1) - 1 do
		local option = menu.options[i]
		local text = tostring(option.name)
		if option.subOption and depth < 3 then text = text .. "[" .. names(menu:getSubMenu(option.subOption), depth + 1) .. "]" end
		out[#out + 1] = text
	end
	return table.concat(out, "|")
end

local function menu_state()
	local menu = getPlayerContextMenu(0)
	if menu and menu:getIsVisible() and (menu.numOptions or 1) > 1 then
		note(string.format("menu_box %.0f %.0f %.0f %.0f itemHgt=%s pad=%s", menu:getAbsoluteX(), menu:getAbsoluteY(), menu:getWidth(), menu:getHeight(), tostring(menu.itemHgt), tostring(menu.padTopBottom)))
		note("menu " .. names(menu, 0))
		local pad, hgt = menu.padTopBottom or 0, menu.itemHgt or 20
		for i = 1, menu.numOptions - 1 do
			note(string.format("menu_opt %d %s %.0f %.0f", i, tostring(menu.options[i].name), menu:getAbsoluteX() + menu:getWidth() / 2, menu:getAbsoluteY() + pad + (i - 1) * hgt + hgt / 2))
		end
	else
		note("menu none")
	end
end

local function door_key()
	local player = getSpecificPlayer(0)
	local best, bd
	each_target(15, function(o, kind)
		if kind == "door" then
			local d = (o:getX() - player:getX()) ^ 2 + (o:getY() - player:getY()) ^ 2
			if not bd or d < bd then best, bd = o, d end
		end
	end)
	if not best then note("door_missing") return end
	best:setKeyId(4242)
	local key = player:getInventory():AddItem("Base.Key1")
	key:setKeyId(4242)
	item_count = item_count + 1
	items[item_count] = key
	local sx, sy = ISCoordConversion.ToScreen(best:getX(), best:getY(), 0)
	note(string.format("door_key %d %d %.0f %.0f id=%d", best:getX(), best:getY(), sx, sy, item_count))
end

local function player_screen()
	local p = getSpecificPlayer(0)
	return ISCoordConversion.ToScreen(p:getX(), p:getY(), 0)
end

-- ToScreen of our engine answers twice the offsets the picture shows at zoom 1 (a tile is 64 by 32 pixels in the picture, 128 by 64 in the answer): the pixel is the middle of the window plus half the difference
local TO_SCREEN_SCALE = 0.5

local function door_pixel(o)
	local px, py = player_screen()
	local sx, sy = ISCoordConversion.ToScreen(o:getX() + 0.5, o:getY() + 0.5, 0)
	return getCore():getScreenWidth() / 2 + TO_SCREEN_SCALE * (sx - px), getCore():getScreenHeight() / 2 + TO_SCREEN_SCALE * (sy - py)
end

local function door_flags(radius)
	local rows_out = {}
	each_target(radius, function(o, kind)
		if kind == "door" then
			local qx, qy = door_pixel(o)
			rows_out[#rows_out + 1] = string.format("door_flag %d %d %s %s %s %.0f %.0f", o:getX(), o:getY(), tostring(o:getKeyId()), tostring(o:isHighlighted(0)), tostring(o:getHighlightColor(0)), qx, qy)
		end
	end)
	note("door_flags " .. #rows_out)
	for _, line in ipairs(rows_out) do note(line) end
end

local function pixel_of(x, y, z)
	local px, py = player_screen()
	local sx, sy = ISCoordConversion.ToScreen(x, y, z)
	note(string.format("pixel %.0f %.0f", getCore():getScreenWidth() / 2 + TO_SCREEN_SCALE * (sx - px), getCore():getScreenHeight() / 2 + TO_SCREEN_SCALE * (sy - py)))
end

-- `door_key_for X Y ID`: the door of the square X,Y gets the key id ID, and a key with that id goes into the inventory
local function door_key_for(x, y, id)
	local found
	each_target(20, function(o, kind) if kind == "door" and o:getX() == x and o:getY() == y then found = o end end)
	if not found then note("door_missing") return end
	found:setKeyId(id)
	local key = getSpecificPlayer(0):getInventory():AddItem("Base.Key1")
	key:setKeyId(id)
	item_count = item_count + 1
	items[item_count] = key
	local qx, qy = door_pixel(found)
	note(string.format("door_key_for %d %d %.0f %.0f id=%d", x, y, qx, qy, item_count))
end

local function tree()
	local player = getSpecificPlayer(0)
	local px, py = math.floor(player:getX()), math.floor(player:getY())
	local best, bd
	for dx = -30, 30 do
		for dy = -30, 30 do
			local sq = getCell():getGridSquare(px + dx, py + dy, 0)
			if sq then
				local objects = sq:getObjects()
				for i = 0, objects:size() - 1 do
					local o = objects:get(i)
					if instanceof(o, "IsoTree") then
						local d = dx * dx + dy * dy
						if not bd or d < bd then best, bd = o, d end
					end
				end
			end
		end
	end
	if not best then note("tree_missing") return end
	local sx, sy = ISCoordConversion.ToScreen(best:getX() + 0.5, best:getY() + 0.5, 0)
	note(string.format("tree %d %d %.0f %.0f", best:getX(), best:getY(), sx, sy))
end

local function run(line)
	local word, rest = line:match("^(%S+)%s*(.*)$")
	if word == "scene" then
		local a, b, c, d = rest:match("^(%-?%d+) (%-?%d+) (%-?%d+) (%-?%d+)$")
		set_scene(tonumber(a), tonumber(b), tonumber(c), tonumber(d))
	elseif word == "stand_at" then
		local x, y = rest:match("^(%S+) (%S+)$")
		stand_at(tonumber(x), tonumber(y))
		shut_character_window()
		note("stood")
	elseif word == "loot_open" then loot_open()
	elseif word == "loot_hide" then
		getPlayerLoot(0):setVisible(false)
		note("loot_hide")
	elseif word == "buttons" then buttons()
	elseif word == "flags" then flags()
	elseif word == "page_buttons" then page_buttons()
	elseif word == "outline_option" then
		getCore():setOptionDoContainerOutline(rest == "1")
		note("outline_option " .. tostring(getCore():getOptionDoContainerOutline()))
	elseif word == "outlines" then
		local r, on = rest:match("^(%d+) (%d)$")
		outlines(tonumber(r), on == "1")
	elseif word == "fog" then fog(tonumber(rest) or 0)
	elseif word == "ground" then ground()
	elseif word == "square" then
		local x, y = rest:match("^(%-?%d+) (%-?%d+)$")
		square_facts(tonumber(x), tonumber(y))
	elseif word == "frames_reset" then frames_reset()
	elseif word == "frames_report" then frames_report()
	elseif word == "zombies" then zombies()
	elseif word == "time_of_day" then
		getGameTime():setTimeOfDay(tonumber(rest))
		note("time_of_day " .. rest)
	elseif word == "zoom_state" then
		note(string.format("zoom_state %.4f", getCore():getZoom(0)))
	elseif word == "give" then
		local kind, cond = rest:match("^(%S+)%s*(%S*)$")
		give(kind, cond ~= "" and cond or nil)
	elseif word == "hold" then
		local id, which = rest:match("^(%S+) (%S+)$")
		hold(id, which)
	elseif word == "hands" then hands()
	elseif word == "wear_back" then wear_back(rest)
	elseif word == "inventory_open" then inventory_open()
	elseif word == "rows" then rows()
	elseif word == "menu_state" then menu_state()
	elseif word == "door_key" then door_key()
	elseif word == "pixel" then
		local x, y, z = rest:match("^(%S+) (%S+) (%S+)$")
		pixel_of(tonumber(x), tonumber(y), tonumber(z))
	elseif word == "door_flags" then door_flags(tonumber(rest))
	elseif word == "door_key_for" then
		local x, y, id = rest:match("^(%-?%d+) (%-?%d+) (%d+)$")
		door_key_for(tonumber(x), tonumber(y), tonumber(id))
	elseif word == "tree" then tree()
	elseif word == "screen" then
		local x, y, z = rest:match("^(%S+) (%S+) (%S+)$")
		local sx, sy = ISCoordConversion.ToScreen(tonumber(x), tonumber(y), tonumber(z))
		note(string.format("screen %.0f %.0f", sx, sy))
	elseif word == "exec" then
		local fn, err = loadstring("local ITEMS = ... " .. rest)
		if not fn then note("exec_error " .. tostring(err)) return end
		local ok, result = pcall(fn, items)
		note((ok and "exec " or "exec_error ") .. tostring(result))
	else
		note("unknown " .. line)
	end
end

local polls = 0
Events.OnTickEvenPaused.Add(function()
	polls = polls + 1
	if state ~= "game" or polls % POLL_EVERY ~= 0 then return end
	local line = command()
	if line and line ~= "" then
		clear_command()
		local ok, err = pcall(run, line)
		if not ok then note("driver_error " .. tostring(err)) end
	end
end)
