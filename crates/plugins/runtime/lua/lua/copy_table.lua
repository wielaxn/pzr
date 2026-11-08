-- pzr engine script (written for this project; not game material)
-- copyTable(source) returns a deep copy; copyTable(destination, source) empties destination, fills it with a deep
-- copy of source and returns it. Metatables are not copied (spec boot-values B6).
local function deep_copy(value)
	if type(value) ~= 'table' then return value end
	local copy = {}
	for key, item in pairs(value) do copy[key] = deep_copy(item) end
	return copy
end
return function(destination, source)
	if source == nil then return deep_copy(destination) end
	for key in pairs(destination) do destination[key] = nil end
	for key, item in pairs(source) do destination[key] = deep_copy(item) end
	return destination
end
