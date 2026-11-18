-- context: world
-- Object outline against the fog (task OBJ-HIGHLIGHT-2, harness author, 2026-11-17): is the outline drawn under or over the fog layer? The fog of the stock is a layer of the screen that is thin in the middle and thick at the
-- edges, so objects at the edges are used: every container, door and window within 12 squares of the start gets an outline by hand (orange, attached off), pictures at zoom 1 and 0.5 with the fog off and on, with and
-- without the outlines (`fg_<zoom>_<clear|fog>_<off|on>`). The loot window is not opened. Rows `target` (kind, square), `done`. Public Lua API only.
local core = getCore()
local player = getSpecificPlayer(0)
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
end
P.wait(60)
getGameTime():setTimeOfDay(12.0)
local cx, cy = math.floor(player:getX()), math.floor(player:getY())
local targets = {}
for dx = -12, 12 do
	for dy = -12, 12 do
		local sq = getCell():getGridSquare(cx + dx, cy + dy, 0)
		if sq then
			local objects = sq:getObjects()
			for i = 0, objects:size() - 1 do
				local o = objects:get(i)
				local kind
				if instanceof(o, "IsoWindow") then kind = "window"
				elseif instanceof(o, "IsoDoor") then kind = "door"
				elseif o:getContainerCount() > 0 and not instanceof(o, "IsoWorldInventoryObject") and not instanceof(o, "BaseVehicle") then kind = "container" end
				if kind then targets[#targets + 1] = { o = o, kind = kind, x = sq:getX(), y = sq:getY() } end
			end
		end
	end
end
P.emit("target", { start = string.format("%.1f,%.1f", player:getX(), player:getY()), n = #targets })
local colour = core:getObjectHighlitedColor()
local function outlines(on)
	for _, t in ipairs(targets) do
		t.o:setOutlineHighlightCol(0, colour:getR(), colour:getG(), colour:getB(), 1.0)
		t.o:setOutlineHighlight(0, on)
		t.o:setOutlineHlAttached(0, false)
	end
end
local function setFog(on)
	pcall(function()
		local fog = getClimateManager():getClimateFloat(ClimateManager.FLOAT_FOG_INTENSITY)
		fog:setEnableAdmin(on)
		if on then fog:setAdminValue(1.0) end
	end)
end
local function zoomTo(target)
	P.mouse(1200, 600) P.wait(10)
	local steps = 0
	while math.abs(core:getZoom(0) - target) > 0.01 and steps < 14 do
		P.wheel(core:getZoom(0) > target and 1 or -1)
		P.wait(40)
		steps = steps + 1
	end
	P.wait(60)
end
P.mouse(1200, 600)
for _, z in ipairs({ 1.0, 0.5 }) do
	zoomTo(z)
	local tag = string.format("fg_%03d", math.floor(z * 100 + 0.5))
	setFog(false)
	P.wait(240)
	outlines(false)
	P.wait(20)
	P.shot(tag .. "_clear_off")
	outlines(true)
	P.wait(20)
	P.shot(tag .. "_clear_on")
	outlines(false)
	setFog(true)
	P.wait(360)
	P.shot(tag .. "_fog_off")
	outlines(true)
	P.wait(20)
	P.shot(tag .. "_fog_on")
	outlines(false)
end
setFog(false)
for _, t in ipairs(targets) do
	P.emit("target", { kind = t.kind, square = t.x .. "," .. t.y })
end
P.emit("done", {})
