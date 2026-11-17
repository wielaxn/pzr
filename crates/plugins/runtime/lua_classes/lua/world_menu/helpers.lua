-- pzr engine script (written for this project; not game material)
-- The pieces every block of the world menu shares (spec/sim/world-interaction.md WI43): the table the blocks register on, the entry and tooltip makers.
local menu, facts = ...
menu.blocks = {}
local helpers = {}
menu.helpers = helpers

--- The key a line of a tooltip names: the interact key.
function helpers.interactKeyName()
	return getKeyName(getCore():getKey("Interact"))
end

--- A tooltip that is not shown by itself: the menu shows it beside its entry.
function helpers.tooltip(name, description)
	local tip = ISToolTip:new()
	tip:initialise()
	tip:setVisible(false)
	tip.name = name
	tip.description = description
	return tip
end

--- The tooltip of an entry that a key or a click also does: "Info", the way to do it.
function helpers.infoTooltip(key, ...)
	return helpers.tooltip(getText("ContextMenu_Info"), getText(key, ...))
end

--- A parent entry with a submenu of its own; the submenu is returned with the entry.
function helpers.parentEntry(context, label, target)
	local option = context:addOption(label, target, nil)
	local sub = ISContextMenu:getNew(context)
	context:addSubMenu(option, sub)
	return option, sub
end

--- Takes the parent entry out again when its submenu has nothing in it (WI43).
function helpers.dropEmptyParent(context, sub)
	if sub.numOptions <= 1 then
		context:removeLastOption()
		return true
	end
	return false
end

--- Whether the player carries an item of this type anywhere.
function helpers.carries(player, itemType)
	return player:getInventory():containsTypeRecurse(itemType)
end

--- Whether the player carries at least `count` items of this full type.
function helpers.carriesCount(player, fullType, count)
	return player:getInventory():getItemCountRecurse(fullType) >= count
end
