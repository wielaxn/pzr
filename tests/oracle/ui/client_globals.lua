-- context: menu
-- Every global of the client Lua world at the main menu (name, type, size of tables, class name of class tables), the shape check for the boot harness of our host.
-- The probe mod's own global `P` is left out.
local names = {}
for k, v in pairs(_G) do
	if type(k) == "string" and k ~= "P" then names[#names + 1] = k end
end
local sorted = {}
for i = 1, #names do sorted[i] = names[i] end
-- insertion sort in chunks: the game's table.sort overflows on long lists
for i = 2, #sorted do
	local v = sorted[i]
	local j = i - 1
	while j >= 1 and sorted[j] > v do sorted[j + 1] = sorted[j] j = j - 1 end
	sorted[j + 1] = v
end
local rows = {}
for _, k in ipairs(sorted) do
	local v = _G[k]
	local t = type(v)
	local size = nil
	local class = nil
	if t == "table" then
		size = 0
		for _ in pairs(v) do size = size + 1 end
		local c = rawget(v, "class")
		if c ~= nil then class = tostring(c) end
	end
	rows[#rows + 1] = { k, t, size, class }
	if #rows == 200 then
		P.emit("globals_chunk", { rows = rows })
		rows = {}
	end
end
if #rows > 0 then P.emit("globals_chunk", { rows = rows }) end
P.emit("globals_count", { count = #sorted })
