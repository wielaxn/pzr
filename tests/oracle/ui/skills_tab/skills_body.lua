-- The body of the Skills and Info tab oracle (task SKILLS-TAB). It runs on the stock client (through the probe mod, scripts skills_*.lua next to it) and on ours (the driver
-- skills_driver.lua), the same text on both sides, so every difference is a difference of the two games and not of the scripts. Public Lua API only.
-- It plays the creation screens for a description (profession, traits), waits for the world, writes the rows the two tabs read (the perk list, the character's levels,
-- experience, boosts, the tabs' own elements) and takes a picture of each tab; then it applies the description's later changes (experience added) and does it again.
-- The chunk returns a function(P, D): P has emit(tag, table), wait(frames), shot(name) and in_game(); D is the description {name =, profession =, traits = {...}, later = {...}}.

-- How far the Skills page is scrolled for the picture of its lower rows (the window is taller than the screen).
local LOWER_BY = 330

local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return S(v) end return "err:" .. S(v):sub(1, 80) end

local function members(obj)
	local names = {}
	local meta = getmetatable(obj)
	if meta and meta.__index then for k, v in pairs(meta.__index) do if type(v) == "function" then names[#names + 1] = k end end end
	table.sort(names)
	return table.concat(names, ",")
end

local function press_next(P)
	local main = MainScreen.instance
	local function press(screen)
		if screen and screen.getIsVisible and screen:getIsVisible() then screen:onOptionMouseDown({ internal = "NEXT" }) return true end
	end
	if press(WorldSelect and WorldSelect.instance) then return end
	if main.sandOptions and main.sandOptions:getIsVisible() then main.sandOptions:onOptionMouseDown({ internal = "PLAY" }) return end
	if press(MapSpawnSelect and MapSpawnSelect.instance) then return end
	if press(main.charCreationProfession) then return end
	press(main.charCreationMain)
end

local function start_solo()
	local solo = MainScreen.instance.soloScreen
	ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
	solo:setVisible(true)
	solo:onItemClick(solo.panels[1], 0, 0)
	solo:clickPlay()
end

local function pick(list, text, handler, screen)
	for i = 1, #list.items do
		if list.items[i].text == text then list.selected = i handler(screen, list.items[i].item) return true end
	end
	return false
end

local function choose_description(P, D)
	local screen = MainScreen.instance.charCreationProfession
	if D.profession then
		P.emit("choose_profession", { name = D.profession, found = pick(screen.listboxProf, D.profession, screen.onSelectProf, screen) })
	end
	for _, trait in ipairs(D.traits or {}) do
		local found = pick(screen.listboxTrait, trait, screen.onDblClickTrait, screen) or pick(screen.listboxBadTrait, trait, screen.onDblClickBadTrait, screen)
		P.emit("choose_trait", { name = trait, found = found })
	end
	local boosts = {}
	for i = 1, #screen.listboxXpBoost.items do local row = screen.listboxXpBoost.items[i] boosts[#boosts + 1] = S(row.text) .. "=" .. S(row.item and row.item.level) end
	P.emit("creation_boosts", { points = screen.pointToSpend, boosts = boosts })
end

-- The character's name and sex are random draws that change the width of the Info tab and its rows: both games pin them on the appearance screen.
local PINNED_FORENAME, PINNED_SURNAME = "Pat", "Quinn"
local MALE_OPTION = 2

local function pin_name_and_sex(P, screen)
	local ok, err = pcall(function()
		screen.genderCombo.selected = MALE_OPTION
		screen:onGenderSelected(screen.genderCombo)
		screen.forenameEntry:setText(PINNED_FORENAME)
		screen.surnameEntry:setText(PINNED_SURNAME)
	end)
	P.emit("pinned_name", { ok = ok, err = S(err), female = S(screen.female), forename = S(screen.forenameEntry:getText()), surname = S(screen.surnameEntry:getText()) })
end

local function play_creation(P, D)
	local pinned = false
	P.wait(60)
	if P.start_solo then P.start_solo() else start_solo() end
	local chosen = false
	for _ = 1, 400 do
		P.wait(20)
		if P.in_game() then return end
		local main = MainScreen.instance
		if not chosen and main.charCreationProfession and main.charCreationProfession:getIsVisible() then
			P.wait(20)
			choose_description(P, D)
			chosen = true
			P.wait(20)
		end
		local appearance = main.charCreationMain
		if appearance and appearance:getIsVisible() and not pinned then
			pinned = true
			P.wait(10)
			pin_name_and_sex(P, appearance)
		end
		press_next(P)
	end
end

local function wait_for_world(P)
	for _ = 1, 3000 do
		if P.in_game() and getPlayer() then break end
		P.wait(10)
	end
	P.wait(120)
end

local function perk_row(player, xp, perk)
	local type_ = perk:getType()
	return {
		id = S(type_), name = try(perk.getName, perk), parent = try(perk.getParent, perk), passiv = try(perk.isPassiv, perk), index = try(perk.index, perk), custom = try(perk.isCustom, perk),
		xps = try(function() local t = {} for l = 1, 10 do t[#t + 1] = perk["getXp" .. l](perk) end return table.concat(t, ",") end),
		totals = try(function() local t = {} for l = 1, 10 do t[#t + 1] = perk:getTotalXpForLevel(l) end return table.concat(t, ",") end),
		xpForLevel = try(function() local t = {} for l = 0, 11 do t[#t + 1] = perk:getXpForLevel(l) end return table.concat(t, ",") end),
		totalEdge = try(function() return perk:getTotalXpForLevel(0) .. "," .. perk:getTotalXpForLevel(11) end),
		level = try(player.getPerkLevel, player, type_), xp = try(xp.getXP, xp, type_), boost = try(xp.getPerkBoost, xp, type_), multiplier = try(xp.getMultiplier, xp, type_),
		listName = try(PerkFactory.getPerkName, type_), parentIsNone = try(function() return perk:getParent() == Perks.None end), typeIsEntry = try(function() return perk:getType() == perk end),
		entryIsConstant = try(function() return PerkFactory.getPerk(type_) == type_ end), typeIsConstant = try(function() return type_ == Perks[S(type_)] end),
		byName = try(function() return PerkFactory.getPerkFromName(S(type_)) == perk end), fromString = try(function() return Perks.FromString(S(type_)) == type_ end),
	}
end

local function dump_state(P, tag)
	local player = getPlayer()
	local xp = player:getXp()
	local list = PerkFactory.PerkList
	P.emit(tag .. "_perklist", { size = list:size() })
	for i = 0, list:size() - 1 do P.emit(tag .. "_perk", perk_row(player, xp, list:get(i))) end
	local traits = {}
	local known = player:getCharacterTraits():getKnownTraits()
	for i = 0, known:size() - 1 do traits[#traits + 1] = S(known:get(i)) end
	local desc = player:getDescriptor()
	local function boost_summary()
		local map = desc:getXPBoostMap()
		local parts = {}
		for i = 0, list:size() - 1 do
			local value = map:get(list:get(i):getType())
			if value then parts[#parts + 1] = S(list:get(i):getType()) .. "=" .. S(value) end
		end
		return table.concat(parts, ",")
	end
	P.emit(tag .. "_player", { profession = S(desc:getCharacterProfession()), traits = traits, total_xp = try(xp.getTotalXp, xp), boost_map = try(boost_summary),
		boost_map_size = try(function() return desc:getXPBoostMap():size() end), max_weight = try(player.getMaxWeight, player), name = try(desc.getForename, desc),
		female = try(desc.isFemale, desc) })
end

local function element_row(el, depth)
	local row = { depth = depth, class = S(el.Type or el.type or el.name), x = try(el.getX, el), y = try(el.getY, el), w = try(el.getWidth, el), h = try(el.getHeight, el) }
	for _, key in ipairs({ "title", "name", "text", "tooltip" }) do
		local v = el[key]
		if type(v) == "string" then row[key] = v end
	end
	return row
end

local function walk(P, tag, el, depth, count)
	if count[1] > 400 or depth > 6 then return end
	count[1] = count[1] + 1
	P.emit(tag .. "_element", element_row(el, depth))
	if el.items then
		for i, item in ipairs(el.items) do
			if i > 80 then break end
			P.emit(tag .. "_item", { depth = depth, i = i, text = S(item.text), height = S(item.height) })
		end
	end
	local children = el.children
	if type(children) == "table" then
		local ordered = {}
		for _, child in pairs(children) do ordered[#ordered + 1] = child end
		table.sort(ordered, function(a, b) return (tonumber(try(a.getY, a)) or 0) < (tonumber(try(b.getY, b)) or 0) end)
		for _, child in ipairs(ordered) do walk(P, tag, child, depth + 1, count) end
	end
end

local function look_at_tab(P, window, view_name, tag)
	window.panel:activateView(view_name)
	P.wait(40)
	P.emit(tag .. "_window", { x = window:getX(), y = window:getY(), w = window:getWidth(), h = window:getHeight(), active = S(window.panel.activeView and window.panel.activeView.name) })
	for _, view in ipairs(window.panel.viewList) do
		if view.name == view_name then walk(P, tag, view.view, 0, { 0 }) end
	end
	P.shot(tag)
end

-- A black page behind the windows, so that the world (a different place and light in each game) does not show through their translucent backgrounds in the pictures.
local function black_page()
	local page = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
	page.backgroundColor = { r = 0, g = 0, b = 0, a = 1 }
	page.borderColor = { r = 0, g = 0, b = 0, a = 0 }
	page:initialise()
	page:addToUIManager()
	page:backMost()
	return page
end

local function skills_view(window)
	for _, view in ipairs(window.panel.viewList) do
		if view.name == "Skills" then return view.view end
	end
end

local function look_at_tabs(P, tag)
	local page = black_page()
	local window = getPlayerInfoPanel(0)
	window:setVisible(true)
	P.wait(40)
	local names = {}
	for _, view in ipairs(window.panel.viewList) do names[#names + 1] = S(view.name) end
	P.emit(tag .. "_tabs", names)
	look_at_tab(P, window, "Info", tag .. "_info")
	look_at_tab(P, window, "Skills", tag .. "_skills")
	local view = skills_view(window)
	view:setYScroll(-LOWER_BY)
	P.wait(20)
	P.emit(tag .. "_skills_low_window", { x = window:getX(), y = window:getY(), w = window:getWidth(), h = window:getHeight(), scroll = view:getYScroll() })
	P.shot(tag .. "_skills_low")
	view:setYScroll(0)
	page:removeFromUIManager()
end

local function apply_later(P, change)
	local player = getPlayer()
	local xp = player:getXp()
	for _, step in ipairs(change) do
		local perk = Perks[step[1]]
		xp:AddXP(perk, step[2], false, false, false)
	end
	P.wait(30)
end

-- The hair and beard styles are random draws whose names change the width of the Info tab: both games set the same ones before the tabs are opened.
local PINNED_HAIR, PINNED_BEARD = "Short", ""

local function pin_look(P)
	local ok, err = pcall(function()
		local player = getPlayer()
		local visual = player:getHumanVisual()
		visual:setHairModel(PINNED_HAIR)
		visual:setBeardModel(PINNED_BEARD)
		player:resetModel()
	end)
	P.emit("pinned_look", { ok = ok, err = S(err) })
	P.wait(30)
end

return function(P, D)
	play_creation(P, D)
	wait_for_world(P)
	pin_look(P)
	P.emit("start", { name = D.name })
	P.emit("members", { perk = try(function() return members(PerkFactory.getPerk(Perks.Woodwork)) end), xp = try(function() return members(getPlayer():getXp()) end),
		descriptor = try(function() return members(getPlayer():getDescriptor()) end) })
	P.emit("perks_table", { none = S(Perks.None), melee = S(Perks.Melee), melting = S(Perks.Melting), passiv = S(Perks.Passiv), max = S(Perks.MAX), maxIndex = try(Perks.getMaxIndex),
		noneIndex = try(function() return Perks.None:index() end), maxIndexOf = try(function() return Perks.MAX:index() end), fromIndex3 = try(Perks.fromIndex, 3),
		fromIndex20 = try(Perks.fromIndex, 20), noneName = try(function() return Perks.None:getName() end), noneParent = try(function() return Perks.None:getParent() end),
		axeName = try(function() return Perks.Axe:getName() end), axeParent = try(function() return Perks.Axe:getParent() end), axeId = try(function() return Perks.Axe:getId() end),
		axeToString = try(function() return tostring(Perks.Axe) end), entryToString = try(function() return tostring(PerkFactory.PerkList:get(1)) end),
		listClass = try(function() return PerkFactory.PerkList:getClass() end), perkClass = try(function() return PerkFactory.PerkList:get(1):getClass() end),
		perkNameField = try(function() return PerkFactory.PerkList:get(1).name end), perkParentField = try(function() return PerkFactory.PerkList:get(1).parent end),
		perkPassivField = try(function() return PerkFactory.PerkList:get(1).passiv end), perkTranslation = try(function() return PerkFactory.PerkList:get(1).translation end),
		boostMapClass = try(function() return getPlayer():getDescriptor():getXPBoostMap():getClass() end),
		boostWoodwork = try(function() return getPlayer():getDescriptor():getXPBoostMap():get(Perks.Woodwork) end),
		perkMembers = try(function() return members(PerkFactory.PerkList:get(1)) end), listMembers = try(function() return members(PerkFactory.PerkList) end) })
	dump_state(P, D.name)
	look_at_tabs(P, D.name)
	if D.later then
		apply_later(P, D.later)
		dump_state(P, D.name .. "_later")
		look_at_tabs(P, D.name .. "_later")
	end
	P.done()
end
