-- context: world
-- The black of the unseen squares under the fog, stock pictures (task FOG-SHADOW-LOOK, harness author, 2026-11-21): the kitchen of our window run `.local/ui/ours_today/fog` (the character on the square
-- 10714,9988 beside the counter 10715,9988, hour 12, the interface as the game starts: the inventory and loot pages as title bars), fog 0, 0.5 and 1.0 (the climate manager's admin override, as HL_outline_fog.lua) at zoom 1 and 0.5, each picture three times
-- (`a`, `b`, `c`, 20 frames apart: the fog pattern drifts, the black does not). Shots `fs_<zoom 100|050>_<fog 000|050|100>_<a|b|c>`. Rows `scene`, `state`, `done`. Public Lua API only.
-- Not set: the character's facing (read back and noted: the cone of the seen squares depends on it).
local core = getCore()
local player = getSpecificPlayer(0)
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
end
P.wait(60)
local STAND_X, STAND_Y = 10714.5, 9988.5
local FOG_SETTLE_FRAMES = 420
local FOGS = { 0.0, 0.5, 1.0 }
local ZOOMS = { 1.0, 0.5 }

local function setFog(value)
	local ok = pcall(function()
		local fog = getClimateManager():getClimateFloat(ClimateManager.FLOAT_FOG_INTENSITY)
		fog:setEnableAdmin(true)
		fog:setAdminValue(value)
	end)
	return ok
end
local function fogRead()
	local ok, v = pcall(function() return getClimateManager():getClimateFloat(ClimateManager.FLOAT_FOG_INTENSITY):getFinalValue() end)
	return ok and v or "err"
end
local function standAt(x, y)
	player:setX(x) player:setY(y) P.call(player, "setLx", x) P.call(player, "setLy", y)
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

setFog(0.0)
standAt(STAND_X, STAND_Y)
getGameTime():setTimeOfDay(12.0)
P.wait(300)
P.wait(60)
local dir = tostring(player:getDir())
P.emit("scene", { stand = STAND_X .. "," .. STAND_Y, start_dir = dir, hour = getGameTime():getTimeOfDay(), square_room = tostring(player:getSquare() and player:getSquare():getRoom() ~= nil) })
P.mouse(1200, 600)
for _, z in ipairs(ZOOMS) do
	zoomTo(z)
	for _, f in ipairs(FOGS) do
		local ok = setFog(f)
		getGameTime():setTimeOfDay(12.0)
		P.wait(FOG_SETTLE_FRAMES)
		local tag = string.format("fs_%03d_%03d", math.floor(z * 100 + 0.5), math.floor(f * 100 + 0.5))
		P.emit("state", { tag = tag, zoom = core:getZoom(0), fog_set = f, fog_ok = tostring(ok), fog_read = fogRead(), dir = tostring(player:getDir()),
			player = string.format("%.2f,%.2f", player:getX(), player:getY()) })
		for _, rep in ipairs({ "a", "b", "c" }) do
			P.shot(tag .. "_" .. rep)
			P.wait(20)
		end
	end
end
setFog(0.0)
P.emit("done", {})
