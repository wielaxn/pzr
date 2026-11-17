-- context: menu
-- The map groups of the install as the map choice screens build them. Rows: sb_groups.
local function S(v) if v == nil then return "nil" end return tostring(v) end
P.wait(60)
local g = MapGroups.new()
g:createGroups()
local rows = { "n=" .. S(g:getNumberOfGroups()) }
for i = 0, g:getNumberOfGroups() - 1 do
	local l = g:getMapDirectoriesInGroup(i)
	local t = {}
	for j = 0, l:size() - 1 do t[#t + 1] = S(l:get(j)) end
	rows[#rows + 1] = i .. ":" .. table.concat(t, ",")
end
P.emit("sb_groups", { r = table.concat(rows, " | ") })
P.done()
