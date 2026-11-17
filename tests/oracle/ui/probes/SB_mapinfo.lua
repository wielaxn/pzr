-- context: menu
-- What getMapInfo answers for the map folders of the install, and the spawn region files: field by field. Rows: sb_mapinfo.
local function S(v) if v == nil then return "nil" end return tostring(v) end
P.wait(60)
local g = MapGroups.new()
g:createGroups()
local l = g:getMapDirectoriesInGroup(0)
for j = 0, l:size() - 1 do
	local dir = l:get(j)
	local info = getMapInfo(dir)
	local keys = {}
	if type(info) == "table" then
		for k, v in pairs(info) do
			local tv = type(v)
			if tv == "number" or tv == "string" or tv == "boolean" then keys[#keys + 1] = tostring(k) .. "=" .. tostring(v):sub(1, 50)
			elseif tv == "table" then local n = 0 for _ in pairs(v) do n = n + 1 end keys[#keys + 1] = tostring(k) .. ":table" .. n
			else keys[#keys + 1] = tostring(k) .. ":" .. tv end
		end
		table.sort(keys)
	end
	P.emit("sb_mapinfo", { dir = dir, type = type(info), fields = table.concat(keys, ";"), spawn = S(fileExists("media/maps/" .. dir .. "/spawnpoints.lua")), regions = S(fileExists("media/maps/" .. dir .. "/spawnregions.lua")),
		thumb = S(fileExists("media/maps/" .. dir .. "/thumb.png")) })
end
P.done()
