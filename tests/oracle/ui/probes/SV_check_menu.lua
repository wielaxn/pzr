-- context: menu
-- The save-check globals at the main menu with the world name set to a name that has no folder and to the name of an existing save folder.
-- Rows: sv_check_menu. Public Lua API only.
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f) local ok, v = pcall(f) if ok then return S(v) end return "err:" .. S(v):sub(1, 100) end
P.wait(60)
local rows = {}
getWorld():setWorld("zz_no_such_world")
getWorld():setGameMode("Sandbox")
for _, name in ipairs({ "map_ver.bin", "players.db", "" }) do
	rows[#rows + 1] = "none:" .. name .. "=" .. try(function() return checkSaveFileExists(name) end)
end
rows[#rows + 1] = "none:player=" .. try(function() return checkSavePlayerExists() end)
local saves = getFullSaveDirectoryTable()
rows[#rows + 1] = "saves=" .. try(function() return #saves end)
P.emit("sv_check_menu", { r = table.concat(rows, ";") })
P.done()
