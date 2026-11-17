-- context: menu
-- getLatestSave and getLatestSave's use at the main menu: what the call answers in the stock client after a solo game was saved (run SV_save_bytes first in the same profile is not possible; this reads
-- the answer with no save, and with the latestSave.ini this probe writes). Rows: sv_latest. Public Lua API only.
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function describe(v)
	if type(v) ~= "table" then return type(v) .. ":" .. S(v) end
	local t = {}
	for k, x in pairs(v) do t[#t + 1] = S(k) .. "=" .. describe(x) end
	table.sort(t)
	return "table{" .. table.concat(t, ",") .. "}"
end
P.wait(60)
local w = getFileWriter("../latestSave.ini", true, false)
P.emit("sv_latest", { first = describe(getLatestSave()), cont = S(MainScreen.instance.latestSaveOption ~= nil) })
P.done()
