-- pzr engine script (written for this project; not game material)
-- What the builder records of each object a right click found (spec/sim/world-interaction.md WI41): the fields of the shared table the blocks read.
local menu, facts = ...

local function noteSquare(f, square)
	f.squares = f.squares or {}
	for _, known in ipairs(f.squares) do
		if known == square then return end
	end
	f.squares[#f.squares + 1] = square
end

--- Records one object. A square's other objects are recorded with it when `doSquare` is set.
function menu.fetch(f, object, playerNum, doSquare)
	f.c = (f.c or 0) + 1
	local square = object:getSquare()
	if square then noteSquare(f, square) end
	if instanceof(object, "IsoDoor") then
		f.door = f.door or object
		f.doorKeyId = f.doorKeyId or object:getKeyId()
	elseif instanceof(object, "IsoWindow") then
		f.window = f.window or object
	elseif instanceof(object, "IsoLightSwitch") then
		f.lightSwitch = f.lightSwitch or object
	elseif instanceof(object, "IsoWorldInventoryObject") then
		f.worldItem = f.worldItem or object
	end
	if f.bed == nil and facts.flag(object, "bed") then
		f.bed = object
	end
	f.item = f.item or object
	if doSquare and square then
		local objects = square:getObjects()
		for i = 0, objects:size() - 1 do
			local other = objects:get(i)
			if other ~= object then menu.fetch(f, other, playerNum, false) end
		end
	end
end
