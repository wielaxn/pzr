-- pzr engine script (written for this project; not game material)
function SpawnRegions() return {
            { name = "A", file = "a.lua" },
            { name = "NoFile" },
            { file = "a.lua" },
            { name = "Missing", file = "nowhere.lua" },
            { name = "Both", file = "a.lua", serverfile = "s.lua" },
            { name = "Server", serverfile = "s.lua" },
            { name = "Inline", points = { unemployed = { { posX = 1, posY = 2 } } } },
            { name = "EmptyInline", points = {} },
            "text",
            { name = "A", file = "a.lua" },
        } end
