-- context: menu
-- The game's table.sort on arrays of strings and numbers, random order and already sorted: the sizes at which it fails (the census mod met a stack overflow on a few hundred strings).
-- Expected: Lua errors in the client log (the game logs failures inside pcall); the run is not a clean-error run.
local function strings(n, sorted)
	local t = {}
	for i = 1, n do t[i] = string.format("k%05d", sorted and i or ((i * 7919) % 100003)) end
	return t
end
local function numbers(n, sorted)
	local t = {}
	for i = 1, n do t[i] = sorted and i or ((i * 7919) % 100003) end
	return t
end
local function try(kind, n, sorted)
	local t = (kind == "s") and strings(n, sorted) or numbers(n, sorted)
	local ok, err = pcall(table.sort, t)
	local good = ok
	if ok then for i = 2, #t do if t[i - 1] > t[i] then good = false end end end
	P.emit("table_sort", { kind = kind, n = n, sorted = sorted, ok = ok, ordered = good, err = (not ok) and tostring(err) or nil })
end
for _, n in ipairs({ 50, 100, 150, 200, 300, 400, 500, 750, 1000, 2000 }) do
	try("s", n, false)
	try("s", n, true)
	try("n", n, false)
	try("n", n, true)
end
