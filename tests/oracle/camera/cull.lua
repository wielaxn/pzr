-- Zombie model culling by screen position: one zombie at a time placed on the screen's edge (inside and outside the 100 unit margin), the culled flag read after 30 updates.
-- The screen position is given in zoomed units from the corner of the picture; the world place is found with the game's own screen to world function.
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
M.quiet(true)
local CENTRE = M.CENTRE
local core = getCore()
Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
Pz.wait(60)
local Z = core:getZoom(0)
local ow, oh = core:getOffscreenWidth(0), core:getOffscreenHeight(0)
local function probe(edge, d)
	local sx, sy
	if edge == "right" then sx, sy = ow + d, oh / 2
	elseif edge == "left" then sx, sy = -d, oh / 2
	elseif edge == "top" then sx, sy = ow / 2, -d
	else sx, sy = ow / 2, oh + d end
	local wx = screenToIsoX(0, sx / Z, sy / Z, 0)
	local wy = screenToIsoY(0, sx / Z, sy / Z, 0)
	local z = M.zombie(math.floor(wx) + 0.5, math.floor(wy) + 0.5, CENTRE.x + 300, CENTRE.y + 300)
	if not z then Pz.log({ ev = "cull_probe", edge = edge, d = d, made = false }) return end
	Pz.call(z, "setUseless", true)
	Pz.wait(30)
	local ax, ay = IsoUtils.XToScreen(z:getX(), z:getY(), z:getZ(), 0) - getCameraOffX(), IsoUtils.YToScreen(z:getX(), z:getY(), z:getZ(), 0) - getCameraOffY()
	Pz.log({ ev = "cull_probe", edge = edge, d = d, made = true, culled = Pz.call(z, "isSceneCulled"), sx = ax, sy = ay, ow = ow, oh = oh, alpha = Pz.call(z, "getAlpha"), x = z:getX(), y = z:getY() })
	M.removeZombie(z)
	Pz.wait(5)
end
for _, edge in ipairs({ "right", "left", "top", "bottom" }) do
	for _, d in ipairs({ -60, 0, 60, 90, 99, 110, 140, 220 }) do probe(edge, d) end
end
Pz.clearZombies()
if not Pz.suite then Pz.done() end
