-- context: world
-- Debug mode probe (written for this project): what the world interface shows with and without the engine's debug switch.
-- Run twice: python3 tools/oracle/ui_oracle.py --accept-tos --label dbg-world-debug --debug --script tests/oracle/ui/probes/DBG_world_menu.lua
--            python3 tools/oracle/ui_oracle.py --accept-tos --label dbg-world-normal --script tests/oracle/ui/probes/DBG_world_menu.lua
P.wait(60)
local function try(f, ...) local ok, a, b = pcall(f, ...) if ok then return a, b end return "ERR " .. tostring(a) end
local dbgOpts = getDebugOptions()
P.emit("flags", { getDebug = getDebug(), isDebugEnabled = isDebugEnabled(), coreGetDebug = getCore():getDebug(), options = dbgOpts:getOptionCount() })
local eq = ISEquippedItem and ISEquippedItem.instance
P.emit("sidebar", { instance = eq ~= nil, debugBtn = eq and eq.debugBtn ~= nil or false, arfBtn = eq and eq.recordingBtn ~= nil or false })
local names = {}
if eq then for k, v in pairs(eq) do if type(v) == "table" and v.internal then names[#names + 1] = k .. "=" .. tostring(v.internal) end end end
table.sort(names)
P.emit("sidebar_buttons", { list = names })
P.shot("hud")
local menu = try(ISDebugMenu.OnOpenPanel)
P.emit("open_panel", { result = type(menu), instance = ISDebugMenu.instance ~= nil })
P.wait(30)
if ISDebugMenu.instance then
	local titles = {}
	for _, b in ipairs(ISDebugMenu.instance.buttons or {}) do titles[#titles + 1] = b.tab .. ":" .. tostring(b.title) end
	P.emit("menu_buttons", { n = #titles, list = titles, width = ISDebugMenu.instance:getWidth(), height = ISDebugMenu.instance:getHeight() })
	P.shot("menu_main")
	ISDebugMenu.instance:onClick_Dev()
	P.wait(10)
	P.emit("menu_dev", { height = ISDebugMenu.instance:getHeight() })
	P.shot("menu_dev")
	ISDebugMenu.instance:onClick_Main()
end
-- the cheats window and the debug options window
local cheat = try(ISAdminPowerUI.OnOpenPanel)
P.wait(30)
P.emit("cheats", { result = type(cheat) })
P.shot("cheats")
if DebugOptionsWindow then
	local w = DebugOptionsWindow:new(300, 100, 300, 400)
	w:initialise() w:addToUIManager()
	P.wait(30)
	P.emit("options_window", { cats = w.categories and #w.categories or -1 })
	P.shot("options_window")
end
-- reflection and reload in the client
P.emit("reflect", { numFns = try(getNumClassFunctions, getCore()), numFields = try(getNumClassFields, getCore()), typeMethod = type(Method), typeField = type(Field), typeCoroutine = type(Coroutine) })
P.emit("errors", { count = getLuaDebuggerErrorCount(), list = getLuaDebuggerErrors():size() })
-- the keys of the debug section
for _, key in ipairs({ "Toggle Lua Debugger", "ToggleLuaConsole", "ToggleGodModeInvisible", "ToggleModelsEnabled", "ToggleAnimationText", "ToggleOldRenderer" }) do
	P.emit("key_" .. key, { key = try(getCore().getKey, getCore(), key) })
end
-- god mode key: the first living local player toggles invisible, god mode and no clip with the N key
local pl = getPlayer()
P.emit("player_before", { god = pl:isGodMod(), invisible = pl:isInvisible(), noclip = pl:isNoClip() })
P.key("n") P.wait(10)
P.emit("player_after_n", { god = pl:isGodMod(), invisible = pl:isInvisible(), noclip = pl:isNoClip() })
P.key("n") P.wait(10)
P.emit("player_after_n2", { god = pl:isGodMod(), invisible = pl:isInvisible(), noclip = pl:isNoClip() })
-- the F3 key (models) and the console key
P.emit("console", { visible = UIManager.getDebugConsole():isVisible() })
P.key("grave") P.wait(10)
P.emit("console_after_grave", { visible = UIManager.getDebugConsole():isVisible() })
P.shot("console")
P.done()
