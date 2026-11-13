-- Boot stamps for tools/bench/startup_menu.py: one console line "[pzr_boot] <epoch ms> <name>" per event, the first time it happens.
-- Names: lua_loaded (this file ran), game_boot (OnGameBoot), terms_enter (the terms screen's entry event), terms_drawn (the first interface
-- draw after it), menu_enter (OnMainMenuEnter), menu_drawn (the first interface draw after it), menu_tick (the first menu tick).
local getTimestampMs = getTimestampMs
local seen = {}

local function stamp(name)
	if seen[name] then return end
	seen[name] = true
	print(string.format("[pzr_boot] %d %s", getTimestampMs(), name))
end

stamp("lua_loaded")
Events.OnGameBoot.Add(function() stamp("game_boot") end)
Events.OnGameStateEnter.Add(function() stamp("terms_enter") end)
Events.OnMainMenuEnter.Add(function() stamp("menu_enter") end)
Events.OnFETick.Add(function() if seen.menu_enter then stamp("menu_tick") end end)
Events.OnPostUIDraw.Add(function()
	if seen.terms_enter then stamp("terms_drawn") end
	if seen.menu_enter then stamp("menu_drawn") end
end)
