function SpawnRegions()
	return {
		{ name = "Muldraugh, KY", file = "media/maps/Muldraugh, KY/spawnpoints.lua" },
		{ name = "Custom Server", serverfile = "pzr_oracle_spawnpoints.lua" },
		{ name = "NoFile" },
		{ file = "media/maps/Rosewood, KY/spawnpoints.lua" },
		{ name = "Missing", file = "media/maps/Nowhere/spawnpoints.lua" },
		{ name = "BothFiles", file = "media/maps/Rosewood, KY/spawnpoints.lua", serverfile = "pzr_oracle_spawnpoints.lua" },
		{ name = "Inline", points = { unemployed = { { posX = 1, posY = 2 } } } },
		{ name = "MissingServer", serverfile = "pzr_oracle_nothere.lua" },
		"notatable",
		{ name = "Muldraugh, KY", file = "media/maps/Muldraugh, KY/spawnpoints.lua" },
	}
end
