-- context: menu
-- What the main menu knows of a seeded save (tools/oracle/ui_oracle.py --seed-save): getLatestSave, the save directory tables, getSaveInfo of the folder and the menu's Continue
-- entry. Rows: sv_info. Public Lua API only.
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function describe(v, depth)
	depth = depth or 0
	if type(v) ~= "table" then return type(v) .. ":" .. S(v) end
	if depth > 2 then return "table" end
	local t = {}
	for k, x in pairs(v) do t[#t + 1] = S(k) .. "=" .. describe(x, depth + 1) end
	table.sort(t)
	return "{" .. table.concat(t, ",") .. "}"
end
P.wait(120)
local rows = {}
local function row(name, f) local ok, v = pcall(f) rows[#rows + 1] = name .. "=" .. (ok and S(v) or ("err:" .. S(v))) end
row("latest", function() return describe(getLatestSave()) end)
row("fullDirs", function() return describe(getFullSaveDirectoryTable()) end)
row("dirs", function() return describe(getSaveDirectoryTable()) end)
local full = getFullSaveDirectoryTable()
row("info", function() return describe(getSaveInfo(full[1])) end)
row("hasSaveFiles", function() return S(MainScreen.instance.hasSaveFiles) .. "/" .. S(MainScreen.instance.continueDisabled) end)
row("exists", function() return S(checkSaveFolderExists("Apocalypse/" .. getLatestSave()[1])) end)
P.emit("sv_info", { r = table.concat(rows, " ;; ") })
P.done()
