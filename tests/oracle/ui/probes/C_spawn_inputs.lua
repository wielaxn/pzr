-- context: menu
P.wait(180)
local function dump(t)
	local keys = {}
	for k, v in pairs(t) do keys[#keys + 1] = tostring(k) .. "=" .. type(v) .. ":" .. (type(v) == "table" and "#" or tostring(v)) end
	for i = 2, #keys do local v, j = keys[i], i - 1 while j >= 1 and keys[j] > v do keys[j + 1] = keys[j] j = j - 1 end keys[j + 1] = v end
	return keys
end
local ms = MainScreen.instance
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
ms.soloScreen:setVisible(true)
ms.soloScreen:onItemClick(ms.soloScreen.panels[1], 0, 0)
ms.soloScreen:clickPlay()
P.wait(20)
local out = {}
for _, folder in ipairs({ "Muldraugh, KY", "Rosewood, KY", "Riverside, KY", "West Point, KY" }) do
	local ok, info = pcall(getMapInfo, folder)
	local dumped, text = pcall(dump, info)
	out[folder] = ok and (info and (dumped and text or 'DUMPERR') or "nil") or ("ERR " .. tostring(info))
end
local function join(list) local text = '' for i = 1, #list do text = text .. list[i] .. '|' end return text end
local function try(f) local ok, v = pcall(f) if ok then return tostring(v) end return "ERR " .. tostring(v) end
local names = {}
pcall(function()
	local dirs = getMapDirectoryTable()
	if dirs.size then for i = 0, dirs:size() - 1 do names[#names + 1] = tostring(dirs:get(i)) end
	else for k, v in pairs(dirs) do names[#names + 1] = tostring(k) .. "=" .. tostring(v) end end
end)
P.emit("inputs", { info = out, dirs = join(names), map = try(function() return getWorld():getMap() end), spawn = (MapSpawnSelect and MapSpawnSelect.instance) and dump(MapSpawnSelect.instance) or "none" })
