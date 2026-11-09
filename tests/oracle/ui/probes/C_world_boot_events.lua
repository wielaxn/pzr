-- context: world
-- Spec: spec/ui/boot-and-flow.md B13 to B17 and spec/ui/events.md E1, E12. The order of the loading events is in the census (evseq rows, first firings);
-- this probe adds the state after the game start: Events size (expected 279), the server-Lua events, the player and clock objects.
local n, names = 0, {}
for k in pairs(Events) do n = n + 1 end
local probe = {}
for _, k in ipairs({ "OnForageRequestZone", "OnForageSpot", "OnUseVehicle", "OnVehicleHorn", "OnExitVehicle", "OnPreFillInventoryContextMenuNoItems", "OnFillInventoryContextMenuNoItems", "GrapplerLetGo", "GrappleGrabCollisionCheck" }) do
	probe[k] = (Events[k] ~= nil)
end
P.emit("world_events", { count = n, selected = probe })
local function try(f) local ok, v = pcall(f) if ok then return v end return "ERR" end
P.emit("world_state", {
	ingame = isIngameState(), player = (getPlayer() ~= nil), player_index = try(function() return getPlayer():getPlayerNum() end),
	players = try(getNumActivePlayers), speed = getGameSpeed(), paused = isGamePaused(),
	mode = try(function() return tostring(getCore():getGameMode()) end), world = try(function() return getWorld():getWorld() end),
	map = try(function() return getWorld():getMap() end), day = try(function() return getGameTime():getDay() end),
	latest = try(function() local t = getLatestSave() return { t[1], t[2] } end),
})
