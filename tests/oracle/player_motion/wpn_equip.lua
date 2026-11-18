-- WPN-PROBE-EQUIP on the stock client (spec/sim/weapon-equip.md WE1, WE2, WE5; ledger weapon.equip.menu.002, queue.002, wear.001; QUESTIONS
-- sim.action.live.multiplier.001). The pane menu of the shipped Lua is opened for real items on the real player (ISInventoryPaneContextMenu.createMenu, as
-- tests/oracle/ui/probes/W_wear_ui.lua does) and an entry is chosen as a click does (the option's own function and parameters), so the shipped queue runs at
-- the client's real frame rate. One "wpn_menu" line per menu opened (the entry texts), one "wpn_queue" line per chosen entry (the actions that ran, in order,
-- with the update each started at, the events with their update, the total number of updates, the hands, the floor and the bag afterwards), one
-- "wpn_live" row per update of a bare equip action (the clock readings). Run (alone, or inside wpn_equip_suite.lua):
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wpn_equip --script tests/oracle/player_motion/wpn_equip_suite.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local START = { 10690.5, 9377.5, 0 }
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR:" .. S(v):sub(1, 120) end
local function ty(it) if it == nil then return "nil" end local ok, v = pcall(function() return it:getFullType() end) return ok and v or S(it) end
local function B(b) return b and "t" or "f" end
local function err(where, e) Pz.log({ ev = "wpn_error", where = where, err = S(e):sub(1, 200) }) end

-- the entries of the menu the shipped pane offers, by their texts
local KEY = { primary = "ContextMenu_Equip_Primary", secondary = "ContextMenu_Equip_Secondary", two = "ContextMenu_Equip_Two_Hands" }
local TEXT = {}
for k, v in pairs(KEY) do TEXT[k] = getText(v) end
Pz.log({ ev = "wpn_texts", primary = TEXT.primary, secondary = TEXT.secondary, two = TEXT.two, unequip = getText("ContextMenu_Unequip"), wear = getText("ContextMenu_Wear") })

local evlog, evbase = {}, 0
for _, n in ipairs({ "OnEquipPrimary", "OnEquipSecondary", "OnClothingUpdated" }) do
	if Events[n] then Events[n].Add(function() evlog[#evlog + 1] = n .. "@" .. (Pz.n() - evbase) end) end
end

local function give(t) local it = p:getInventory():AddItem(t) if not it then Pz.log({ ev = "wpn_missing", type = t }) end return it end
local function hands() return "P=" .. ty(p:getPrimaryHandItem()) .. " S=" .. ty(p:getSecondaryHandItem()) .. " var=" .. S(Pz.call(p, "getVariableString", "Weapon")) end
local function worn() local t, w = {}, p:getWornItems() for i = 0, w:size() - 1 do t[#t + 1] = ty(w:get(i):getItem()) end return table.concat(t, ",") end
local function count(c) local t, it = {}, c:getItems() for i = 0, it:size() - 1 do local k = ty(it:get(i)) t[k] = (t[k] or 0) + 1 end local o = {} for k, v in pairs(t) do o[#o + 1] = k .. "x" .. v end table.sort(o) return table.concat(o, ",") end

local function hand(part) return p:getBodyDamage():getBodyPart(BodyPartType[part]) end
local function wound(part, fracture, splint, deep)
	local h = hand(part)
	pcall(function() h:setFractureTime(fracture) end)
	pcall(function() h:setSplint(splint > 0, splint) end)
	pcall(function() h:setDeepWounded(deep) end)
end
local function heal() wound("Hand_R", 0, 0, false) wound("Hand_L", 0, 0, false) end

local sq
local function around()
	local out = {}
	for dx = -1, 1 do for dy = -1, 1 do
		local s = getCell():getGridSquare(math.floor(p:getX()) + dx, math.floor(p:getY()) + dy, 0)
		if s then out[#out + 1] = s end
	end end
	return out
end
local function floorList()
	local t = {}
	for _, s in ipairs(around()) do
		local w = s:getWorldObjects()
		for i = 0, w:size() - 1 do t[#t + 1] = ty(w:get(i):getItem()) .. "@" .. (s:getX() - sq:getX()) .. "," .. (s:getY() - sq:getY()) end
	end
	return table.concat(t, ",")
end
local function clearFloor()
	for _, s in ipairs(around()) do pcall(function() local w = s:getWorldObjects() for i = w:size() - 1, 0, -1 do s:removeWorldObject(w:get(i)) end end) end
end

local function reset()
	pcall(function() ISTimedActionQueue.clear(p) end)
	pcall(function() p:StopAllActionQueue() end)
	heal()
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
	pcall(function() p:clearWornItems() end)
	pcall(function() p:getInventory():clear() end)
	pcall(function() p:resetModel() end)
	Pz.wait(3)
	sq = getCell():getGridSquare(math.floor(p:getX()), math.floor(p:getY()), 0)
	clearFloor()
	Pz.wait(2)
end

local function place()
	Pz.tpHold(START[1], START[2], START[3], 60)
	p:setX(START[1]) p:setY(START[2])
	pcall(function() getPlayerInventory(0):setVisible(true) end)
	pcall(function() getPlayerLoot(0):setVisible(true) end)
	Pz.wait(30)
	sq = getCell():getGridSquare(math.floor(p:getX()), math.floor(p:getY()), 0)
end

local function openMenu(items, inPlayerInventory)
	pcall(function() getPlayerInventory(0):refreshBackpacks() getPlayerLoot(0):refreshBackpacks() end)
	Pz.wait(3)
	local ok, ctx = pcall(ISInventoryPaneContextMenu.createMenu, 0, inPlayerInventory ~= false, items, 300, 300)
	if not ok then return nil, S(ctx) end
	if type(ctx) ~= "table" then ctx = (getPlayerContextMenu and getPlayerContextMenu(0)) or ISContextMenu.instance end
	return ctx
end
local function names(ctx)
	local t = {}
	for _, o in ipairs(ctx and ctx.options or {}) do t[#t + 1] = S(o.name) end
	return table.concat(t, "|")
end
local function closeMenu(ctx)
	pcall(function() if ctx.closeAll then ctx:closeAll() else ctx:removeFromUIManager() end end)
	Pz.wait(2)
end
local function has(ctx, text)
	for _, o in ipairs(ctx and ctx.options or {}) do if o.name == text then return true end end
	return false
end
local function pick(ctx, text)
	for _, o in ipairs(ctx and ctx.options or {}) do
		if o.name == text then
			local ok, e = pcall(o.onSelect, o.target, o.param1, o.param2, o.param3, o.param4, o.param5, o.param6, o.param7, o.param8, o.param9, o.param10)
			if not ok then err("pick " .. text, e) end
			return ok
		end
	end
	return false
end

-- one menu: log the entries and which of the three equip entries are there
local function menuRow(tag, items, inPlayerInventory)
	local ctx, e = openMenu(items, inPlayerInventory)
	if not ctx then Pz.log({ ev = "wpn_menu", tag = tag, err = e }) return nil end
	Pz.log({ ev = "wpn_menu", tag = tag, primary = B(has(ctx, TEXT.primary)), secondary = B(has(ctx, TEXT.secondary)), two = B(has(ctx, TEXT.two)),
		entries = names(ctx), hands = hands() })
	closeMenu(ctx)
	return true
end

-- choose an entry, run the queue to its end, one line
local function chooseAndRun(tag, items, text, inPlayerInventory, max)
	local ctx, e = openMenu(items, inPlayerInventory)
	if not ctx then Pz.log({ ev = "wpn_queue", tag = tag, err = e }) return end
	local entries = names(ctx)
	evlog, evbase = {}, Pz.n()
	local q = ISTimedActionQueue.getTimedActionQueue(p)
	local chosen = pick(ctx, text)
	closeMenu(ctx)
	local seq, last, n = {}, nil, 0
	local gt = getGameTime()
	local tf0, m0 = gt:getThirtyFPSMultiplier(), gt:getMultiplier()
	local u0 = Pz.n()
	while n < (max or 400) do
		local head = q.queue[1]
		local key = head and (S(head.Type) .. ":" .. S(head.maxTime)) or "idle"
		if key ~= last and key ~= "idle" then seq[#seq + 1] = (Pz.n() - u0) .. "=" .. key end
		last = key
		if not head and p:getCharacterActions():size() == 0 then break end
		Pz.wait(1)
		n = n + 1
	end
	Pz.wait(2)
	Pz.log({ ev = "wpn_queue", tag = tag, chosen = chosen, entries = entries, updates = n, seq = table.concat(seq, " "), events = table.concat(evlog, " "), hands = hands(),
		worn = worn(), inv = count(p:getInventory()), floor = floorList(), tf = tf0, mult = m0 })
end

-- ---------------------------------------------------------------- 0. what the script data says about the replace-when-unequip rule
local function scriptCensus()
	local n, first = 0, {}
	local ok, all = pcall(function() return getScriptManager():getAllItems() end)
	if not ok or not all then err("allItems", all) return end
	for i = 0, all:size() - 1 do
		local s = all:get(i)
		local v = try(function() return s:getReplaceWhenUnequip() end)
		if v ~= nil and v ~= "nil" and v ~= "" and v ~= false and not S(v):find("^ERR") then
			n = n + 1
			if #first < 6 then first[#first + 1] = S(s:getFullName()) .. "=" .. S(v) end
		end
	end
	Pz.log({ ev = "wpn_census", items = all:size(), replaceWhenUnequip = n, first = table.concat(first, ";") })
end

-- ---------------------------------------------------------------- 1. the equip entries of the menu (WE1)
local function menuSection()
	-- plain items, no wound
	local function simple(tag, type, cond)
		reset()
		local it = give(type)
		if it and cond then pcall(function() it:setCondition(cond) end) end
		menuRow(tag, { it })
		return it
	end
	simple("m.hammer", "Base.Hammer")
	simple("m.axe_twohand", "Base.Axe")
	simple("m.bat", "Base.BaseballBat")
	simple("m.rifle_requires_both", "Base.HuntingRifle")
	simple("m.pistol", "Base.Pistol")
	simple("m.molotov", "Base.Molotov")
	-- broken weapons (WE1: the primary entry of a broken weapon, the two-hands entry, the secondary entry)
	simple("m.broken_hammer", "Base.Hammer", 0)
	simple("m.broken_axe", "Base.Axe", 0)
	simple("m.broken_bat", "Base.BaseballBat", 0)
	simple("m.broken_pistol", "Base.Pistol", 0)
	simple("m.broken_rifle", "Base.HuntingRifle", 0)
	simple("m.cond1_axe", "Base.Axe", 1)
	-- a selection of a broken and a good weapon, in both orders
	for _, order in ipairs({ "broken_first", "good_first" }) do
		reset()
		local bad, good = give("Base.Hammer"), give("Base.Hammer")
		bad:setCondition(0)
		menuRow("m.selection_" .. order, order == "broken_first" and { bad, good } or { good, bad })
	end
	-- a selection of a weapon and a non-weapon
	reset()
	local a, b = give("Base.Hammer"), give("Base.Apple")
	a:setCondition(0)
	menuRow("m.selection_broken_hammer_and_apple", { a, b })
	-- the hands: the same item in the primary, the secondary, both hands
	reset()
	local h = give("Base.Hammer") p:setPrimaryHandItem(h)
	menuRow("m.hammer_in_primary", { h })
	p:setPrimaryHandItem(nil) p:setSecondaryHandItem(h)
	menuRow("m.hammer_in_secondary", { h })
	reset()
	local ax = give("Base.Axe") p:setPrimaryHandItem(ax) p:setSecondaryHandItem(ax)
	menuRow("m.axe_in_both", { ax })
	reset()
	local ri = give("Base.HuntingRifle") p:setPrimaryHandItem(ri) p:setSecondaryHandItem(ri)
	menuRow("m.rifle_in_both", { ri })
	reset()
	local br = give("Base.Axe") br:setCondition(0) p:setPrimaryHandItem(br) p:setSecondaryHandItem(br)
	menuRow("m.broken_axe_in_both", { br })
	-- the wounds (WE1): fracture, splinted fracture, deep wound of each hand
	local W = {
		{ "right_fracture", "Hand_R", 20, 0, false }, { "right_fracture_splinted", "Hand_R", 20, 0.6, false }, { "right_fracture_splint_only_flag", "Hand_R", 0, 0.6, false },
		{ "right_deep", "Hand_R", 0, 0, true }, { "left_fracture", "Hand_L", 20, 0, false }, { "left_fracture_splinted", "Hand_L", 20, 0.6, false }, { "left_deep", "Hand_L", 0, 0, true },
	}
	for _, w in ipairs(W) do
		for _, kind in ipairs({ "Base.Hammer", "Base.Axe", "Base.HuntingRifle" }) do
			reset()
			wound(w[2], w[3], w[4], w[5])
			local it = give(kind)
			menuRow("m.wound." .. w[1] .. "." .. kind:gsub("Base%.", ""), { it })
		end
	end
	reset()
	wound("Hand_R", 20, 0, false) wound("Hand_L", 20, 0, false)
	menuRow("m.wound.both_fractured.Hammer", { give("Base.Hammer") })
	heal()
	-- non-weapon holdables
	for _, t in ipairs({ "Base.Bag_Schoolbag", "Base.Bag_DuffelBag", "Base.Torch", "Base.Apple", "Base.PaintBlack", "Base.BucketEmpty", "Base.PetrolCan", "Base.Bleach",
		"Base.BroccoliBagSeed", "Base.TomatoBagSeed", "Base.Spoon", "Base.Pillow", "Base.Radio", "Base.KnapsackSprayer", "Base.KnapsackSprayer_Stowed", "Base.Generator",
		"Base.CorpseMale", "Base.Umbrella" }) do
		reset()
		local ok, it = pcall(give, t)
		if ok and it then menuRow("m.holdable." .. t:gsub("Base%.", ""), { it }) else Pz.log({ ev = "wpn_menu", tag = "m.holdable." .. t, err = "no such item" }) end
	end
	-- the items the script says replace when unequipped (none in the scripts is a result too): two of the first ones the census found
	reset()
	for _, t in ipairs({ "Base.Bag_DuffelBag", "Base.PaintBlack" }) do
		local it = give(t)
		p:setPrimaryHandItem(it)
		menuRow("m.replace.in_primary." .. t:gsub("Base%.", ""), { it })
		p:setPrimaryHandItem(nil) p:setSecondaryHandItem(it)
		menuRow("m.replace.in_secondary." .. t:gsub("Base%.", ""), { it })
		p:setSecondaryHandItem(nil)
	end
	-- a worn bag and worn clothing: the entries of the pane
	reset()
	local bag = give("Base.Bag_Schoolbag")
	pcall(function() p:setWornItem(bag:canBeEquipped(), bag) end)
	menuRow("m.worn_bag", { bag })
	reset()
	local ts = give("Base.Tshirt_DefaultTEXTURE_TINT")
	menuRow("m.clothing_unworn", { ts })
	pcall(function() p:setWornItem(ts:getBodyLocation(), ts) end)
	menuRow("m.clothing_worn", { ts })
	reset()
	local sp = give("Base.KnapsackSprayer")
	pcall(function() p:setWornItem(sp:getBodyLocation(), sp) p:resetModel() end)
	menuRow("m.sprayer_worn", { sp })
end

-- ---------------------------------------------------------------- 2. what the entries queue (WE2, WE5)
local function queueSection()
	-- baseline: the plain equip entries from the inventory, at the real frame rate
	reset()
	chooseAndRun("q.inv.hammer_primary", { give("Base.Hammer") }, TEXT.primary)
	reset()
	chooseAndRun("q.inv.hammer_secondary", { give("Base.Hammer") }, TEXT.secondary)
	reset()
	chooseAndRun("q.inv.axe_two_hands", { give("Base.Axe") }, TEXT.two)
	reset()
	chooseAndRun("q.inv.rifle_two_hands", { give("Base.HuntingRifle") }, TEXT.two)
	-- an item in a bag in the inventory
	reset()
	local bag = give("Base.Bag_Schoolbag")
	local inner = bag:getInventory():AddItem("Base.Hammer")
	chooseAndRun("q.bag.hammer_primary", { inner }, TEXT.primary)
	-- an item in a bag that is worn
	reset()
	local wb = give("Base.Bag_Schoolbag")
	pcall(function() p:setWornItem(wb:canBeEquipped(), wb) end)
	local in2 = wb:getInventory():AddItem("Base.Hammer")
	chooseAndRun("q.wornbag.hammer_primary", { in2 }, TEXT.primary)
	-- an item on the floor (the loot pane): found through the floor container the pane shows
	reset()
	local fi = sq:AddWorldInventoryItem(instanceItem("Base.Hammer"), 0.5, 0.5, 0)
	Pz.wait(3)
	local fitem = try(function() return fi:getItem() end)
	local fcont = try(function() return ISInventoryPage.GetFloorContainer(0) end)
	Pz.log({ ev = "wpn_floor_probe", worldItem = S(fi), item = ty(fitem), floorContainer = S(fcont), floorList = floorList() })
	pcall(function() getPlayerLoot(0):refreshBackpacks() end)
	Pz.wait(3)
	local listed = {}
	if type(fcont) == "userdata" then
		local its = fcont:getItems()
		for i = 0, its:size() - 1 do listed[#listed + 1] = its:get(i) end
	end
	Pz.log({ ev = "wpn_floor_probe", listed = #listed })
	if listed[1] then
		chooseAndRun("q.floor.hammer_primary", { listed[1] }, TEXT.primary, false)
	elseif type(fitem) == "userdata" then
		chooseAndRun("q.floor.hammer_primary_worlditem", { fitem }, TEXT.primary, false)
	end
	-- a forced-drop item in the primary hand (a generator, a corpse), then equip a hammer
	for _, t in ipairs({ "Base.Generator", "Base.CorpseMale" }) do
		reset()
		local ok, heavy = pcall(give, t)
		if ok and heavy then
			p:setPrimaryHandItem(heavy)
			local h = give("Base.Hammer")
			Pz.log({ ev = "wpn_heavy", type = t, forceDrop = S(try(function() return heavy:isForceDropHeavyItem() end)), hands = hands() })
			chooseAndRun("q.heavy_in_primary." .. t:gsub("Base%.", ""), { h }, TEXT.primary)
		end
	end
	-- a generator in the secondary hand
	reset()
	local g = give("Base.Generator") p:setSecondaryHandItem(g)
	chooseAndRun("q.heavy_in_secondary.Generator", { give("Base.Hammer") }, TEXT.secondary)
	-- the sprayer on the back, equipped in the hands (the swap of a worn back item that replaces the primary hand)
	reset()
	local sp = give("Base.KnapsackSprayer")
	pcall(function() p:setWornItem(sp:getBodyLocation(), sp) p:resetModel() end)
	Pz.log({ ev = "wpn_sprayer", worn = worn(), canBeEquipped = S(try(function() return sp:canBeEquipped() end)), bodyLocation = S(try(function() return sp:getBodyLocation() end)) })
	chooseAndRun("q.sprayer_worn.equip_primary", { sp }, TEXT.primary)
	reset()
	local sp2 = give("Base.KnapsackSprayer")
	chooseAndRun("q.sprayer_unworn.equip_primary", { sp2 }, TEXT.primary)
	-- a worn bag unequipped by the menu
	reset()
	local wb2 = give("Base.Bag_Schoolbag")
	pcall(function() p:setWornItem(wb2:canBeEquipped(), wb2) end)
	chooseAndRun("q.wornbag.unequip", { wb2 }, getText("ContextMenu_Unequip"))
	-- a bag in a hand, then unequip
	reset()
	local hb = give("Base.Bag_DuffelBag") p:setPrimaryHandItem(hb)
	chooseAndRun("q.bag_in_hand.unequip", { hb }, getText("ContextMenu_Unequip"))
	-- a hammer in the primary hand, equipped again, and equipped in the other hand (the swap case of WE5)
	reset()
	local h2 = give("Base.Hammer") p:setPrimaryHandItem(h2)
	chooseAndRun("q.hammer_in_primary.equip_secondary", { h2 }, TEXT.secondary)
	-- a handgun primary over a weapon in the secondary, a knife secondary over a handgun in the primary
	reset()
	p:setSecondaryHandItem(give("Base.Hammer"))
	chooseAndRun("q.handgun_primary_over_hammer_secondary", { give("Base.Pistol") }, TEXT.primary)
	reset()
	p:setPrimaryHandItem(give("Base.Pistol"))
	chooseAndRun("q.knife_secondary_over_handgun_primary", { give("Base.KitchenKnife") }, TEXT.secondary)
	reset()
	p:setPrimaryHandItem(give("Base.Pistol"))
	chooseAndRun("q.torch_secondary_over_handgun_primary", { give("Base.Torch") }, TEXT.secondary)
	reset()
	p:setSecondaryHandItem(give("Base.Torch"))
	chooseAndRun("q.handgun_primary_over_torch_secondary", { give("Base.Pistol") }, TEXT.primary)
	reset()
	p:setPrimaryHandItem(give("Base.Hammer")) p:setSecondaryHandItem(give("Base.Torch"))
	chooseAndRun("q.torch_in_secondary_equip_hammer_secondary", { give("Base.Axe") }, TEXT.two)
	-- the equip of a non-weapon with a switch-on: a torch equipped is switched on
	reset()
	local to = give("Base.Torch")
	chooseAndRun("q.torch_primary", { to }, TEXT.primary)
	Pz.log({ ev = "wpn_torch", activated = S(try(function() return to:isActivated() end)) })
end

-- ---------------------------------------------------------------- 3. wear and take off through the pane (weapon.equip.wear.001)
local function wearSection()
	reset()
	local shirt, hat = give("Base.Tshirt_DefaultTEXTURE_TINT"), give("Base.Hat_Fedora")
	chooseAndRun("w.shirt", { shirt }, getText("ContextMenu_Wear"))
	chooseAndRun("w.hat", { hat }, getText("ContextMenu_Wear"))
	chooseAndRun("w.takeoff_shirt", { shirt }, getText("ContextMenu_Unequip"))
end

-- ---------------------------------------------------------------- 4. the live update count of the equip action (sim.action.live.multiplier.001)
local function liveRows(tag, repeats)
	local gt = getGameTime()
	for rep = 1, repeats do
		reset()
		local h = give("Base.Hammer")
		local q = ISTimedActionQueue.getTimedActionQueue(p)
		local ok, e = pcall(function() ISTimedActionQueue.add(ISEquipWeaponAction:new(p, h, 50, true, false)) end)
		if not ok then err("live add", e) return end
		local n, u0, ms0 = 0, Pz.n(), getTimestampMs()
		while (q.queue[1] or p:getCharacterActions():size() > 0) and n < 400 do
			local head = q.queue[1]
			local delta = head and try(function() return head.action:getJobDelta() end) or "nil"
			if n < 3 or n % 10 == 0 then
				Pz.log({ ev = "wpn_live", tag = tag, rep = rep, i = n, tf = gt:getThirtyFPSMultiplier(), mult = gt:getMultiplier(), delta = delta,
					fps = try(function() return getAverageFPS() end) })
			end
			Pz.wait(1) n = n + 1
		end
		Pz.log({ ev = "wpn_live_end", tag = tag, rep = rep, updates = n, ms = getTimestampMs() - ms0, mult = gt:getMultiplier(), tf = gt:getThirtyFPSMultiplier(), hands = hands() })
	end
end

local function liveSection()
	liveRows("speed1", 3)
	-- the Lua setter of the multiplier (the live-game test saw no change of the per-update count)
	local gt = getGameTime()
	local m0 = gt:getMultiplier()
	pcall(function() gt:setMultiplier(1.25) end)
	Pz.log({ ev = "wpn_live_set", asked = 1.25, now = gt:getMultiplier() })
	liveRows("setMultiplier1.25", 1)
	pcall(function() gt:setMultiplier(m0) end)
	-- the game speed control (the player's own speed buttons)
	for _, speed in ipairs({ 2, 3 }) do
		local ok, e = pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(speed) end)
		Pz.log({ ev = "wpn_live_speed", speed = speed, ok = ok, err = (not ok) and S(e):sub(1, 100) or nil, now = gt:getMultiplier() })
		Pz.wait(10)
		liveRows("speed" .. speed, 1)
	end
	pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(1) end)
	Pz.wait(10)
	liveRows("speed1_again", 1)
end

place()
scriptCensus()
-- Pz.equipSections (a set of section names) limits the run to those sections
-- a section runs as a thread of its own: a Lua error ends that section (the runner logs it) and the next one starts (a pcall cannot hold a yield)
local function section(name, f)
	if Pz.equipSections and not Pz.equipSections[name] then return end
	Pz.log({ ev = "wpn_section", name = name, state = "start" })
	local co = Pz.spawn(f)
	while coroutine.status(co) ~= "dead" do Pz.wait(1) end
	Pz.log({ ev = "wpn_section", name = name, state = "end" })
end
section("menu", menuSection)
section("queue", queueSection)
section("wear", wearSection)
section("live", liveSection)
reset()
if not Pz.suite then Pz.done() end
