-- context: menu
-- The global functions and a few classes' methods the main menu's checkSaveFile calls, in order, in the stock client over a seeded save. Rows: sv_check_calls. Public Lua API only.
local function S(v) if v == nil then return "nil" end return tostring(v) end
P.wait(120)
local main = MainScreen.instance
local latest = getLatestSave()
getWorld():setGameMode(latest[2])
getWorld():setWorld(latest[1])
local calls = {}
local skip = { print = true, pairs = true, ipairs = true, next = true, type = true, tostring = true, tonumber = true, pcall = true, error = true, assert = true, select = true, unpack = true,
	setmetatable = true, getmetatable = true, rawget = true, rawset = true, rawequal = true, require = true, loadstring = true, load = true, collectgarbage = true, instanceof = true, isTable = true, typeof = true }
local function wrapTable(name, t)
	if type(t) ~= "table" then return end
	for k, v in pairs(t) do
		if type(v) == "function" and not (string.sub(k, 1, 2) == "__") then
			t[k] = function(...) calls[#calls + 1] = name .. "." .. k return v(...) end
		end
	end
end
local function methodsOf(obj) local mt = getmetatable(obj) return mt and (mt.__index or mt) end
wrapTable("World", methodsOf(getWorld()))
wrapTable("Core", methodsOf(getCore()))
wrapTable("ActiveMods", methodsOf(ActiveMods.getById("currentGame")))
wrapTable("Sandbox", methodsOf(getSandboxOptions()))
wrapTable("MapGroups", methodsOf(MapGroups.new()))
wrapTable("GameTime", methodsOf(getGameTime()))
for k, v in pairs(_G) do
	if type(v) == "function" and not skip[k] then
		_G[k] = function(...) local r = v(...) calls[#calls + 1] = "G." .. k .. ((k == "getText" or k == "getTextOrNull") and ("(" .. S((...)) .. ")=" .. S(r)) or "") return r end
	end
end
local ok, r = pcall(function() return main:checkSaveFile() end)
local t, last = {}, nil
for _, n in ipairs(calls) do if n ~= last then t[#t + 1] = n end last = n end
P.emit("sv_check_calls", { ok = S(ok), r = S(r), calls = table.concat(t, " ") })
P.done()
