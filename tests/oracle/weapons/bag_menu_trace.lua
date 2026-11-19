-- weapon.equip.menu.003 on the stock client: the pane menu of the shipped Lua for a bag in a hand and a bag worn on the back (stock rows m.replace.in_primary.Bag_DuffelBag,
-- m.worn_bag), and WHICH ENGINE ANSWERS the menu reads. Two observations, both from the running game and not from any source:
--  (1) "bag_getters": the answers of the engine's getters that a menu could read for the item and the player (is it equipped, worn, a container, its body location, what
--      it can be worn at), for a bag in the inventory, in the primary hand, worn on the back, and for a worn T-shirt and a hammer in a hand (the cases ours offers Unequip for);
--  (2) "bag_calls": the methods that the menu builder CALLS on the bag, the bag's class and the player while it builds the menu (the class method tables are wrapped to
--      record each call; the wrapper is removed at once), so the list names the answers the menu reads; one list per case.
-- Run (inside a session): the part "bag_menu_trace.lua" of tests/oracle/weapons/wpn2_rest_suite.lua, or alone:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label bagtrace --script tests/oracle/weapons/bag_menu_trace.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local START = { 10690.5, 9377.5, 0 }
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return S(v) end return "ERR:" .. S(v):sub(1, 80) end
local function ty(it) if it == nil then return "nil" end local ok, v = pcall(function() return it:getFullType() end) return ok and v or S(it) end

local function reset()
	pcall(function() ISTimedActionQueue.clear(p) end)
	pcall(function() p:StopAllActionQueue() end)
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
	pcall(function() p:clearWornItems() end)
	pcall(function() p:getInventory():clear() end)
	pcall(function() p:resetModel() end)
	Pz.wait(4)
end
Pz.tpHold(START[1], START[2], START[3], 60)
pcall(function() getPlayerInventory(0):setVisible(true) getPlayerLoot(0):setVisible(true) end)
Pz.wait(30)

local function getters(tag, it)
	local r = { ev = "bag_getters", tag = tag, item = ty(it) }
	local function item(name, ...) local a = { ... } r["i." .. name] = try(function() return it[name](it, unpack(a)) end) end
	local function player(name, ...) local a = { ... } r["p." .. name] = try(function() return p[name](p, unpack(a)) end) end
	for _, n in ipairs({ "isEquipped", "isWorn", "isInPlayerInventory", "canBeEquipped", "getBodyLocation", "isCanBeEquipped", "getClothingItem", "isRequiresEquippedBothHands",
		"isTwoHandWeapon", "getType", "getCategory", "getDisplayCategory", "isEquippedClothing", "getEquipParent", "getWorldItem", "getContainer", "getAttachedSlot", "isHeavyItem",
		"getAttachmentType", "getReplaceInPrimaryHand", "getReplaceInSecondHand", "canBeActivated", "isUseWhileEquipped" }) do item(n) end
	for _, n in ipairs({ "isEquipped", "isEquippedClothing", "isHandItem", "isPrimaryHandItem", "isSecondaryHandItem", "isItemInBothHands", "isWearingItem", "isAttachedItem",
		"getWornItem", "isHandItemSecondary" }) do player(n, it) end
	r["inst.InventoryContainer"] = try(function() return instanceof(it, "InventoryContainer") end)
	r["inst.Clothing"] = try(function() return instanceof(it, "Clothing") end)
	local okl, loc = pcall(function() return it:canBeEquipped() or it:getBodyLocation() end)
	r["p.getWornItem(loc)"] = (okl and loc) and try(function() return ty(p:getWornItem(loc)) end) or "nolocation"
	r["worn.list"] = try(function() local t, w = {}, p:getWornItems() for i = 0, w:size() - 1 do t[#t + 1] = ty(w:get(i):getItem()) .. "@" .. S(w:get(i):getLocation()) end return table.concat(t, ",") end)
	Pz.log(r)
end

-- the wrapper: replace every function of a class method table by one that records its name and calls the original
local calls, wrapped = {}, {}
local function wrapTable(label, obj)
	local mt = getmetatable(obj)
	if mt == nil then Pz.log({ ev = "bag_trace_info", label = label, mt = "none" }) return end
	local idx = mt.__index
	local info = { ev = "bag_trace_info", label = label, mtype = type(mt), idxType = type(idx) }
	if type(idx) ~= "table" then Pz.log(info) return end
	local n = 0
	local names = {}
	for k, v in pairs(idx) do names[#names + 1] = k end
	for _, k in ipairs(names) do
		local v = idx[k]
		if type(v) == "function" then
			local orig = v
			idx[k] = function(...) calls[#calls + 1] = label .. "." .. k return orig(...) end
			wrapped[#wrapped + 1] = { idx, k, orig }
			n = n + 1
		end
	end
	info.wrapped = n
	Pz.log(info)
end
local function unwrap() for _, w in ipairs(wrapped) do w[1][w[2]] = w[3] end wrapped = {} end

local function openMenu(items)
	pcall(function() getPlayerInventory(0):refreshBackpacks() getPlayerLoot(0):refreshBackpacks() end)
	Pz.wait(3)
	local ok, ctx = pcall(ISInventoryPaneContextMenu.createMenu, 0, true, items, 300, 300)
	if not ok then return nil, S(ctx) end
	if type(ctx) ~= "table" then ctx = (getPlayerContextMenu and getPlayerContextMenu(0)) or ISContextMenu.instance end
	return ctx
end
local function names(ctx) local t = {} for _, o in ipairs(ctx and ctx.options or {}) do t[#t + 1] = S(o.name) end return table.concat(t, "|") end
local function closeMenu(ctx) pcall(function() if ctx.closeAll then ctx:closeAll() else ctx:removeFromUIManager() end end) Pz.wait(2) end

local function traced(tag, it, tracePlayer)
	getters(tag, it)
	calls = {}
	wrapTable("item", it)
	if tracePlayer then wrapTable("player", p) end
	local ctx, e = openMenu({ it })
	unwrap()
	local seen, list = {}, {}
	for _, c in ipairs(calls) do if not seen[c] then seen[c] = true list[#list + 1] = c end end
	if not ctx then Pz.log({ ev = "bag_menu", tag = tag, err = e }) return end
	Pz.log({ ev = "bag_menu", tag = tag, entries = names(ctx) })
	Pz.log({ ev = "bag_calls", tag = tag, n = #calls, distinct = #list, list = table.concat(list, " ") })
	closeMenu(ctx)
end

-- 1. a bag in the inventory only (the reference)
reset()
local bag = p:getInventory():AddItem("Base.Bag_DuffelBag")
traced("bag_in_inventory", bag, true)
-- 2. a bag in the primary hand
reset()
bag = p:getInventory():AddItem("Base.Bag_DuffelBag")
p:setPrimaryHandItem(bag)
Pz.wait(4)
traced("bag_in_primary", bag, true)
-- 3. a bag worn on the back
reset()
bag = p:getInventory():AddItem("Base.Bag_DuffelBag")
local loc = bag:canBeEquipped()
Pz.log({ ev = "bag_wear", location = S(loc) })
local okw, ew = pcall(function() p:setWornItem(loc, bag) end)
Pz.log({ ev = "bag_wear", set = S(okw), err = okw and "" or S(ew):sub(1, 120) })
Pz.wait(4)
traced("bag_worn", bag, true)
-- 4. a bag worn and the same in the primary hand cannot be; a second bag of another kind worn (a school bag), for the class of the answers
reset()
local sb = p:getInventory():AddItem("Base.Bag_Schoolbag")
if sb then
	pcall(function() p:setWornItem(sb:canBeEquipped(), sb) end)
	Pz.wait(4)
	traced("schoolbag_worn", sb, true)
end
-- 5. a worn T-shirt (ours offers Unequip here)
reset()
local ts = p:getInventory():AddItem("Base.Tshirt_DefaultTEXTURE")
if ts then
	pcall(function() p:setWornItem(ts:getBodyLocation(), ts) end)
	Pz.wait(4)
	traced("tshirt_worn", ts, true)
end
-- 6. a hammer in the primary hand (ours offers Unequip here)
reset()
local h = p:getInventory():AddItem("Base.Hammer")
p:setPrimaryHandItem(h)
Pz.wait(4)
traced("hammer_primary", h, true)
reset()
if not Pz.suite then Pz.done() end
