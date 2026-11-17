-- pzr engine script (written for this project; not game material)
-- The Window submenu (spec/sim/world-interaction.md WI45): force, broken glass, sheets, climb through, open or close, smash, curtains, unbarricade.
local menu, facts = ...
local helpers = menu.helpers

local function addForce(env, sub, window, w)
	if w.open or w.smashed or not (w.locked or w.permaLocked) or w.playerInRoom then return end
	if not helpers.carries(env.player, "Crowbar") then return end
	sub:addOption(getText("ContextMenu_Force"), env.worldobjects, ISWorldObjectContextMenu.onForceOpen, window, env.playerNum)
end

--- Broken glass in a frame with no barricade: greyed until something is held in the primary hand.
local function addRemoveGlass(env, sub, window, w)
	if not w.smashed or w.glassRemoved or w.barricaded then return end
	local option = sub:addOption(getText("ContextMenu_RemoveBrokenGlass"), env.worldobjects, ISWorldObjectContextMenu.onRemoveBrokenGlass, window, env.playerNum)
	if env.player:getPrimaryHandItem() == nil then
		option.notAvailable = true
		option.toolTip = helpers.tooltip("", getText("Tooltip_RemoveBrokenGlassNoItem"))
	end
end

local function addSheet(env, sub, window, w)
	if not w.curtain and helpers.carries(env.player, "Sheet") then
		sub:addOption(getText("ContextMenu_Add_sheet"), env.worldobjects, ISWorldObjectContextMenu.onAddSheet, window, env.playerNum)
	end
end

local function addClimbThrough(env, sub, window, w)
	if not w.canClimb then return end
	local option = sub:addOption(getText("ContextMenu_Climb_through"), env.worldobjects, ISWorldObjectContextMenu.onClimbThroughWindow, window, env.playerNum)
	local key = w.glassRemoved and "Tooltip_TapKey" or "Tooltip_Climb"
	option.toolTip = helpers.infoTooltip(key, helpers.interactKeyName())
end

--- Close an open window, open a shut one; smashing is offered at a shut window whether or not it is locked.
local function addOpenCloseSmash(env, sub, window, w)
	if w.barricaded or w.smashed then return end
	if w.open then
		local option = sub:addOption(getText("ContextMenu_Close_window"), env.worldobjects, ISWorldObjectContextMenu.onOpenCloseWindow, window, env.playerNum)
		option.toolTip = helpers.infoTooltip("Tooltip_OpenClose", helpers.interactKeyName())
	elseif not w.spriteLocked then
		local option = sub:addOption(getText("ContextMenu_Open_window"), env.worldobjects, ISWorldObjectContextMenu.onOpenCloseWindow, window, env.playerNum)
		option.toolTip = helpers.infoTooltip("Tooltip_OpenClose", helpers.interactKeyName())
		sub:addOption(getText("ContextMenu_Smash_window"), env.worldobjects, ISWorldObjectContextMenu.onSmashWindow, window, env.playerNum)
	end
end

--- The curtain's entries, from the room side only.
local function addCurtain(env, sub, w)
	if not w.curtain or not w.curtainReachable then return end
	local label = w.curtainOpen and getText("ContextMenu_Close_curtains") or getText("ContextMenu_Open_curtains")
	local option = sub:addOption(label, env.worldobjects, ISWorldObjectContextMenu.onOpenCloseCurtain, w.curtain, env.playerNum)
	option.toolTip = helpers.infoTooltip("Tooltip_OpenCloseCurtains", helpers.interactKeyName())
	local remove = sub:addOption(getText("ContextMenu_Remove_curtains"), env.worldobjects, ISWorldObjectContextMenu.onRemoveCurtain, w.curtain, env.playerNum)
	local description = getText("Tooltip_RemoveCurtains", getItemNameFromFullType("Base.Sheet"))
	if facts.flag(w.curtain, "IsMoveAble") then
		description = description .. " <LINE> <LINE> " .. getText("Tooltip_PickUpCurtains")
	end
	remove.toolTip = helpers.tooltip("", description)
end

local function addUnbarricade(env, sub, window, w)
	if not w.barricaded then return end
	if helpers.carries(env.player, "Hammer") or helpers.carries(env.player, "Crowbar") then
		sub:addOption(getText("ContextMenu_Unbarricade"), env.worldobjects, ISWorldObjectContextMenu.onUnbarricade, window, env.playerNum)
	end
end

menu.blocks.window = function(env)
	local window = env.f.window
	local w = window and facts.window(window, env.playerNum)
	if not w then return end
	local option, sub = helpers.parentEntry(env.context, getText("ContextMenu_Window"), nil)
	addForce(env, sub, window, w)
	addRemoveGlass(env, sub, window, w)
	addSheet(env, sub, window, w)
	addClimbThrough(env, sub, window, w)
	addOpenCloseSmash(env, sub, window, w)
	addCurtain(env, sub, w)
	addUnbarricade(env, sub, window, w)
	helpers.dropEmptyParent(env.context, sub)
end
