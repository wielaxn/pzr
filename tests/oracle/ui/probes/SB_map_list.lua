-- context: menu
-- The map screen of the new-game screens after the Custom Sandbox panel was chosen: its map list and what is selected, to find what the screen decides the sandbox page by.
-- Rows: sb_map. Public Lua API only.
local function S(v) if v == nil then return "nil" end return tostring(v) end
P.wait(60)
local solo = MainScreen.instance.soloScreen
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
solo:setVisible(true)
P.wait(30)
local panel = solo.panels[5]
P.mouse(panel:getAbsoluteX() + 100, panel:getAbsoluteY() + 100)
P.wait(10)
P.click(1)
P.wait(20)
solo:clickPlay()
P.wait(60)
local m = MapSpawnSelect.instance
local function scal(t)
	local keys = {}
	for k, v in pairs(t) do
		local tv = type(v)
		if tv == "number" or tv == "string" or tv == "boolean" then keys[#keys + 1] = tostring(k) .. "=" .. tostring(v):sub(1, 40) end
	end
	table.sort(keys)
	return table.concat(keys, ";")
end
P.emit("sb_map", { what = "listbox", v = scal(m.listbox) })
local items = {}
for i, it in ipairs(m.listbox.items) do items[#items + 1] = i .. ":" .. S(it.text) .. "/" .. S(type(it.item) == "table" and (it.item.name or it.item.map or "t") or it.item) end
P.emit("sb_map", { what = "items", v = table.concat(items, " | ") })
local function listing(name, t)
	local out = {}
	for k, v in pairs(t or {}) do out[#out + 1] = S(k) .. "=" .. S(type(v) == "table" and (v.name or v.text or "t") or v) end
	table.sort(out)
	P.emit("sb_map", { what = name, v = table.concat(out, " | ") })
end
listing("sortedList", m.sortedList) listing("notSortedList", m.notSortedList)
P.emit("sb_map", { what = "mapPanel", v = scal(m.mapPanel) })
P.emit("sb_map", { what = "misc", v = S(m:hasChoices()) .. "|" .. S(getCore():getSelectedMap()) .. "|" .. S(getWorld():getWorld()) .. "|" .. S(MainScreen.instance.soloScreen.selectedItem and 1) })
