-- pzr engine script (written for this project; not game material)
-- The builder the shipped menu code calls (spec/sim/world-interaction.md WI40 to WI42): `fetch` notes what a right click found, `createMenuEntries` runs
-- the blocks in the stock's order and ends with the entries every menu has. The blocks are the other chunks of this folder.
local menu, facts = ...

--- The order of the blocks (WI42): the grab entries, the window, the door, the bed, the light switch.
local ORDER = { "grab", "window", "door", "bed", "lightSwitch" }

--- Builds the entries of the menu for the objects of the click; with `test` set, answers whether any block would add an entry. Answers whether a test call found an entry; a call that builds answers false.
function menu.createMenuEntries(f, context, playerNum, worldobjects, x, y, test)
	local env = {
		f = f, context = context, playerNum = playerNum, player = getSpecificPlayer(playerNum),
		worldobjects = worldobjects, x = x, y = y, test = test,
	}
	local before = context.numOptions
	for _, name in ipairs(ORDER) do
		local block = menu.blocks[name]
		if block then block(env) end
		if test and context.numOptions > before then return true end
	end
	if not env.player:getVehicle() then menu.blocks.tail(env) end
	return test and context.numOptions > before or false
end

ISWorldObjectContextMenuLogic.fetch = menu.fetch
ISWorldObjectContextMenuLogic.createMenuEntries = menu.createMenuEntries
