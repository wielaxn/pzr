-- context: menu
-- What the main menu's checks of a saved game answer in the stock client over a seeded save (ui_oracle.py --seed-save): checkSaveFile and checkMapsAvailable after the world name and the game mode were set the
-- way Continue sets them. Rows: sv_checks. Public Lua API only.
local function S(v) if v == nil then return "nil" end return tostring(v) end
P.wait(120)
local main = MainScreen.instance
local latest = getLatestSave()
getWorld():setGameMode(latest[2])
getWorld():setWorld(latest[1])
local rows = {}
local function row(name, f) local ok, a, b, c = pcall(f) rows[#rows + 1] = name .. "=" .. (ok and (S(a) .. "," .. S(b) .. "," .. S(c)) or ("err:" .. S(a))) end
row("params", function() local i, j = debug and debug.getinfo and debug.getinfo(MainScreen.checkSaveFile, "u"), debug and debug.getinfo and debug.getinfo(MainScreen.checkMapsAvailable, "u") return S(i and i.nparams), S(j and j.nparams) end)
row("checkSaveFile", function() return main:checkSaveFile() end)
row("checkMapsAvailable", function() return main:checkMapsAvailable() end)
row("checkSaveFile(1)", function() return main:checkSaveFile(getSaveInfo(latest[1])) end)
row("checkMapsAvailable(info)", function() return main:checkMapsAvailable(getSaveInfo(latest[1])) end)
row("checkMapsAvailable(name)", function() return main:checkMapsAvailable(getSaveInfo(latest[1]).mapName) end)
P.emit("sv_checks", { r = table.concat(rows, " ;; ") })
P.done()
