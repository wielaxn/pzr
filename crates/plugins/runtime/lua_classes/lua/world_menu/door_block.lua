-- pzr engine script (written for this project; not game material)
-- The Door submenu (spec/sim/world-interaction.md WI44): force, sheets, open or close, lock or unlock, unbarricade.
local menu, facts = ...
local helpers = menu.helpers

--- Whether this player can open the door without breaking it: not barricaded, and not locked by key unless the player stands inside or carries the key (a plain lock
-- does not grey the entry: the toggle itself turns it into a lock by key).
local function couldOpen(d)
	if d.barricaded then return false end
	return not d.lockedByKey or d.playerInRoom or d.hasKey
end

--- Force: a crowbar, the door shut and locked, the player outside the room (greyed with its reason when the door cannot be forced).
local function addForce(env, sub, door, d)
	if d.open or not d.locked or d.playerInRoom then return end
	if not helpers.carries(env.player, "Crowbar") then return end
	local option = sub:addOption(getText("ContextMenu_Force"), env.worldobjects, ISWorldObjectContextMenu.onForceOpen, door, env.playerNum)
	if d.forceLocked then
		option.notAvailable = true
		option.toolTip = helpers.tooltip(getText("ContextMenu_Force"), getText("ContextMenu_Force_cannotBeForced"))
	elseif d.barricaded then
		option.notAvailable = true
		option.toolTip = helpers.tooltip(getText("ContextMenu_Force"), getText("ContextMenu_Force_isBarricaded"))
	end
end

local function addSheet(env, sub, door, d)
	if d.canAddCurtain and helpers.carries(env.player, "Sheet") then
		sub:addOption(getText("ContextMenu_Add_sheet"), env.worldobjects, ISWorldObjectContextMenu.onAddSheet, door, env.playerNum)
	end
end

--- Open or close: always offered; greyed when this player could not open it.
local function addOpenClose(env, sub, door, d)
	local label = d.open and getText("ContextMenu_Close_door") or getText("ContextMenu_Open_door")
	local option = sub:addOption(label, env.worldobjects, ISWorldObjectContextMenu.onOpenCloseDoor, door, env.playerNum)
	if couldOpen(d) then
		option.toolTip = helpers.infoTooltip("Tooltip_OpenClose", helpers.interactKeyName())
	else
		option.notAvailable = true
		option.toolTip = helpers.tooltip(getText("Tooltip_DoorIsLocked"), "")
	end
	return option
end

--- Lock or unlock: a shut door with a key number, for a player who carries the key or stands inside.
local function addLock(env, sub, door, d)
	if d.open or d.keyId == -1 then return end
	if not (d.hasKey or (d.playerInRoom and not d.forceLocked)) then return end
	local option
	if d.lockedByKey then
		option = sub:addOption(getText("ContextMenu_UnlockDoor"), env.worldobjects, ISWorldObjectContextMenu.onUnLockDoor, env.playerNum, door, d.keyId)
	else
		option = sub:addOption(getText("ContextMenu_LockDoor"), env.worldobjects, ISWorldObjectContextMenu.onLockDoor, env.playerNum, door)
	end
	if not couldOpen(d) then
		option.notAvailable = true
		option.toolTip = helpers.tooltip(getText("Tooltip_DoorIsLocked"), "")
	end
end

--- Unbarricade: a plank barricade and a tool to take it off.
local function addUnbarricade(env, sub, door, d)
	if not d.barricaded then return end
	if helpers.carries(env.player, "Hammer") or helpers.carries(env.player, "Crowbar") then
		sub:addOption(getText("ContextMenu_Unbarricade"), env.worldobjects, ISWorldObjectContextMenu.onUnbarricade, door, env.playerNum)
	end
end

menu.blocks.door = function(env)
	local door = env.f.door
	local d = door and facts.door(door, env.playerNum)
	if not d then return end
	local option, sub = helpers.parentEntry(env.context, getText("ContextMenu_Door_option"), nil)
	addForce(env, sub, door, d)
	addSheet(env, sub, door, d)
	addOpenClose(env, sub, door, d)
	addLock(env, sub, door, d)
	addUnbarricade(env, sub, door, d)
	helpers.dropEmptyParent(env.context, sub)
end
