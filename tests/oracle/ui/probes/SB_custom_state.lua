-- context: menu
-- The scalar fields of the screens at the map screen after the Custom Sandbox panel was chosen (to find what the new-game screens decide the sandbox page by).
-- Rows: sb_state per screen table. Public Lua API only.
local function S(v) if v == nil then return "nil" end return tostring(v) end
P.wait(60)
local solo = MainScreen.instance.soloScreen
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
solo:setVisible(true)
P.wait(30)
local panel = solo.panels[5]
P.mouse(panel:getAbsoluteX() + 100, panel:getAbsoluteY() + 100)
P.wait(10)
P.click(1)
P.wait(20)
solo:clickPlay()
P.wait(40)
local function dump(name, t)
	local keys = {}
	for k, v in pairs(t) do
		local tv = type(v)
		if tv == "number" or tv == "string" or tv == "boolean" then keys[#keys + 1] = tostring(k) .. "=" .. tostring(v):sub(1, 40)
		elseif tv == "table" or tv == "userdata" then keys[#keys + 1] = tostring(k) .. ":" .. tv end
	end
	table.sort(keys)
	P.emit("sb_state", { name = name, fields = table.concat(keys, ";") })
end
dump("main", MainScreen.instance)
dump("map", MapSpawnSelect.instance)
dump("sand", MainScreen.instance.sandOptions)
dump("solo", MainScreen.instance.soloScreen)
P.emit("sb_state", { name = "mode", fields = S(getWorld():getGameMode()) .. "|" .. S(getCore():getGameMode()) })
