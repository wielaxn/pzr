-- context: menu
-- The game mode getters after the Custom Sandbox panel and Play: their types and how they print. Rows: sb_modes.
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
local function show(tag)
	local c, w = getCore():getGameMode(), getWorld():getGameMode()
	P.emit("sb_modes", { tag = tag, coreType = type(c), core = S(c), coreEq = S(c == "Sandbox"), worldType = type(w), world = S(w), worldEq = S(w == "Sandbox"),
		core_toString = S(c.toString and c:toString()), world_toString = S(w.toString and w:toString()), core_name = S(c.name and c:name()), challenge = S(getCore():isChallenge()), map = S(getWorld():getMap()), worldName = S(getWorld():getWorld()) })
end
show("panel chosen")
solo:clickPlay()
P.wait(30)
show("after play")
P.emit("sb_modes", { tag = "enum", gm = S(GameMode), sandbox = S(GameMode and GameMode.Sandbox), eqWorld = S(GameMode and GameMode.Sandbox == getWorld():getGameMode()), eqCore = S(GameMode and GameMode.Sandbox == getCore():getGameMode()) })
P.done()
