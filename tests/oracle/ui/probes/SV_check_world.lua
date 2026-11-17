-- context: world
-- The save-check globals inside a running solo world: what checkSaveFileExists and checkSavePlayerExists answer for files of the world's own folder.
-- Rows: sv_check. Public Lua API only.
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f) local ok, v = pcall(f) if ok then return S(v) end return "err:" .. S(v):sub(1, 100) end
P.wait(300)
local rows = {}
for _, name in ipairs({ "map_ver.bin", "players.db", "map_t.bin", "nonexistent.bin", "" }) do
	rows[#rows + 1] = name .. "=" .. try(function() return checkSaveFileExists(name) end)
end
rows[#rows + 1] = "player=" .. try(function() return checkSavePlayerExists() end)
rows[#rows + 1] = "folder=" .. try(function() return checkSaveFolderExists("Apocalypse/nothing") end)
rows[#rows + 1] = "world=" .. try(function() return getWorld():getWorld() end)
rows[#rows + 1] = "dir=" .. try(function() return getSaveInfo and "has" or "no" end)
P.emit("sv_check", { r = table.concat(rows, ";") })
P.done()
