-- context: menu
-- Spec: spec/ui/game-flow.md (the new game screen's modes). What the engine's registry of game modes holds: the constants of `GameMode`, and for each its
-- title, description, thumbnail and video, and what `tostring` gives. Also the names the class table lists.
local function try(f, ...) local ok, a = pcall(f, ...) if ok then return a end return "ERR " .. tostring(a) end
local names = { "APOCALYPSE", "OUTBREAK", "RISING", "EXTINCTION", "SANDBOX", "CHALLENGES", "MULTIPLAYER", "TUTORIAL", "TWENTY_HEIGHT_MINUTES_LATER", "WINTER_IS_COMING", "TOP_OF_THE_WORLD" }
local keys = {}
for k in pairs(GameMode) do keys[#keys + 1] = tostring(k) end
table.sort(keys)
P.emit("gamemode_keys", { keys = keys })
for _, name in ipairs(names) do
	local mode = GameMode[name]
	if mode then
		P.emit("gamemode", {
			const = name,
			string = try(tostring, mode),
			toString = try(function() return mode:toString() end),
			title = try(function() return mode:getTitle() end),
			description = try(function() return mode:getDescription() end),
			thumbnail = try(function() return mode:getThumbnail() end),
			video = try(function() return mode:getVideo() end),
		})
	else
		P.emit("gamemode", { const = name, missing = true })
	end
end
P.emit("core_mode", { core = try(function() return tostring(getCore():getGameMode()) end), world = try(function() return tostring(getWorld():getGameMode()) end) })
