-- context: menu
-- The character creation screen's saved builds in the stock client: a build is saved under a name, listed, and deleted; the file Lua/saved_builds.txt is read back.
-- Rows: sb_build. Public Lua API only.
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function press(screen)
	if screen and screen.getIsVisible and screen:getIsVisible() then screen:onOptionMouseDown({ internal = "NEXT" }) return true end
end
local function fileText(name)
	local r = getFileReader(name, false)
	if not r then return "<none>" end
	local t = {}
	local line = r:readLine()
	while line do t[#t + 1] = line line = r:readLine() end
	r:close()
	return table.concat(t, "\\n")
end
P.wait(60)
local solo = MainScreen.instance.soloScreen
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
solo:setVisible(true)
solo:onItemClick(solo.panels[1], 0, 0)
solo:clickPlay()
for _ = 1, 30 do
	P.wait(20)
	local main = MainScreen.instance
	if main.charCreationMain and main.charCreationMain:getIsVisible() then break end
	if not press(WorldSelect and WorldSelect.instance) then
		if main.sandOptions and main.sandOptions:getIsVisible() then main.sandOptions:onOptionMouseDown({ internal = "PLAY" })
		elseif not press(MapSpawnSelect and MapSpawnSelect.instance) then
			if not press(main.charCreationProfession) then press(main.charCreationMain) end
		end
	end
end
P.wait(60)
local m = MainScreen.instance.charCreationMain
P.emit("sb_build", { stage = "before", file = fileText("saved_builds.txt"), listed = #m.savedBuilds.options })
m.forenameEntry:setText("Pzr")
m.surnameEntry:setText("Tester")
local b = m.saveBuildButton
b.onclick(b.target, b)
P.wait(10)
local ui = UIManager.getUI()
for i = ui:size() - 1, 0, -1 do
	local e = ui:get(i):getTable()
	if type(e) == "table" and e.entry and e.yes then
		e.entry:setText("pzr kept build")
		e.yes.onclick(e.yes.target, e.yes)
		break
	end
end
P.wait(20)
local opts = {}
for i, o in ipairs(m.savedBuilds.options) do opts[#opts + 1] = S(o.text) end
P.emit("sb_build", { stage = "saved", file = fileText("saved_builds.txt"), listed = table.concat(opts, "|") })
P.done()
