-- pzr engine script (written for this project; not game material)
-- The entries every menu on open ground ends with (spec/sim/world-interaction.md WI42): sit on the ground and walk to the clicked place.
local menu, facts = ...

menu.blocks.tail = function(env)
	env.context:addOption(getText("ContextMenu_SitGround"), env.player, ISWorldObjectContextMenu.onSitOnGround)
	env.context:addOption(getText("ContextMenu_Walk_to"), env.worldobjects, ISWorldObjectContextMenu.onWalkTo, env.f.item, env.playerNum)
end
