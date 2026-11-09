-- Mechanisms: the character's render offset, the head camera flag, body states (sit, sneak, asleep), zoom options (levels list, zoom switch off,
-- the Lua list), the offscreen size numbers. Each leg is traced for 120 updates.
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
M.quiet(true)
local CENTRE = M.CENTRE
local core = getCore()
local p = Pz.player()
Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
Pz.wait(60)
local function settle()
	local n0 = Pz.n()
	while Pz.n() - n0 < 1200 and core:getZoom(0) ~= core:getNextZoom(0, 0) do Pz.wait(1) end
	Pz.wait(30)
end
local function leg(tag, n) C.on(tag) Pz.wait(n or 120) C.off() end

Pz.log({ ev = "sizes", W = core:getScreenWidth(), H = core:getScreenHeight(), offW = core:getOffscreenWidth(0), offH = core:getOffscreenHeight(0),
	trueW = core:getOffscreenTrueWidth(), trueH = core:getOffscreenTrueHeight(), pw = getPlayerScreenWidth(0), ph = getPlayerScreenHeight(0),
	pl = getPlayerScreenLeft(0), pt = getPlayerScreenTop(0) })

leg("m_base")
-- calling the two Lua zoom functions does nothing
local z0 = core:getNextZoom(0, 0)
pcall(screenZoomIn) pcall(screenZoomOut) Pz.wait(60)
Pz.log({ ev = "screen_zoom_fns", before = z0, after = core:getNextZoom(0, 0) })
-- setting another character as the camera character: the game sets the player again every frame
do
	local zb = M.zombie(CENTRE.x + 12, CENTRE.y, CENTRE.x, CENTRE.y)
	if zb then
		C.on("m_camchar")
		Pz.wait(20)
		IsoCamera.setCameraCharacter(zb)
		Pz.wait(60)
		Pz.log({ ev = "camchar_now", is_player = tostring(IsoCamera.getCameraCharacter()) == tostring(p) })
		C.off()
		M.removeZombie(zb)
	end
end
p:setOffsetY(10) Pz.wait(5) leg("m_offsety10") p:setOffsetY(-20) Pz.wait(5) leg("m_offsety_m20") p:setOffsetY(0) Pz.wait(5)
Pz.log({ ev = "head_flag", before = p:isHeadCameraZ() })
p:setHeadCameraZ(true) Pz.wait(5) leg("m_headz") p:setHeadCameraZ(false) Pz.wait(5)
p:setSneaking(true) Pz.wait(30) leg("m_sneak") p:setSneaking(false) Pz.wait(30)
p:setSitOnGround(true) Pz.wait(90) leg("m_sit") p:setSitOnGround(false) Pz.wait(90)
p:setAsleep(true) Pz.wait(60) leg("m_asleep") p:setAsleep(false) Pz.wait(60)

-- the zoom list: a custom option list, then the switch off and on
Pz.log({ ev = "levels_before", s = core:getOptionZoomLevels2x(), min = core:getMinZoom(), max = core:getMaxZoom() })
core:setOptionZoomLevels2x("75;125;110;200;75")
core:zoomLevelsChanged()
Pz.wait(60)
Pz.log({ ev = "levels_after", s = core:getOptionZoomLevels2x(), min = core:getMinZoom(), max = core:getMaxZoom(), zoom = core:getZoom(0), tz = core:getNextZoom(0, 0) })
local seq = { core:getNextZoom(0, 1), core:getNextZoom(0, -1) }
Pz.log({ ev = "levels_next", out = seq[1], ["in"] = seq[2] })
local list = {}
for _ = 1, 8 do core:doZoomScroll(0, 1) Pz.wait(2) list[#list + 1] = core:getNextZoom(0, 0) end
for _ = 1, 8 do core:doZoomScroll(0, -1) Pz.wait(2) list[#list + 1] = core:getNextZoom(0, 0) end
Pz.log({ ev = "levels_walk", list = list })
settle()
core:setOptionZoomLevels2x("75;abc;125")      -- one bad element: the whole text is refused
Pz.log({ ev = "levels_bad", s = core:getOptionZoomLevels2x() })
core:setOptionZoomLevels2x("")
core:zoomLevelsChanged()
Pz.wait(60)
Pz.log({ ev = "levels_empty", min = core:getMinZoom(), max = core:getMaxZoom(), zoom = core:getZoom(0) })
core:setOptionZoomLevels2x("50;75;125;150;175;200")
core:zoomLevelsChanged()
Pz.wait(60)
Pz.log({ ev = "levels_default", min = core:getMinZoom(), max = core:getMaxZoom(), zoom = core:getZoom(0) })

-- zoom set to 1.5 first, then Lua setZoomLevels with a list that excludes the current target, then a scroll
core:doZoomScroll(0, 1) Pz.wait(2) core:doZoomScroll(0, 1) Pz.wait(2) settle()
Pz.log({ ev = "pre_setzoomlevels", zoom = core:getZoom(0), tz = core:getNextZoom(0, 0) })
setZoomLevels(1.75, 1.5, 1.25, 1.0)
Pz.log({ ev = "setzoomlevels", min = core:getMinZoom(), max = core:getMaxZoom() })
core:doZoomScroll(0, -1) Pz.wait(2) settle()
Pz.log({ ev = "post_setzoomlevels_in", zoom = core:getZoom(0), tz = core:getNextZoom(0, 0) })
core:doZoomScroll(0, 1) Pz.wait(2) core:doZoomScroll(0, 1) Pz.wait(2) core:doZoomScroll(0, 1) Pz.wait(2) settle()
Pz.log({ ev = "post_setzoomlevels_out", zoom = core:getZoom(0), tz = core:getNextZoom(0, 0) })
-- restore the stock list by the option path
core:setOptionZoomLevels2x("50;75;125;150;175;200") core:zoomLevelsChanged() Pz.wait(60)
Pz.log({ ev = "restored", min = core:getMinZoom(), max = core:getMaxZoom(), zoom = core:getZoom(0) })

-- the zoom switch
core:doZoomScroll(0, 1) Pz.wait(2) settle()
Pz.log({ ev = "switch_before", zoom = core:getZoom(0), tz = core:getNextZoom(0, 0), enabled = core:isZoomEnabled() })
core:setOptionZoom(false) core:zoomOptionChanged(true) Pz.wait(60)
Pz.log({ ev = "switch_off", zoom = core:getZoom(0), tz = core:getNextZoom(0, 0), enabled = core:isZoomEnabled(), min = core:getMinZoom(), max = core:getMaxZoom() })
core:doZoomScroll(0, 1) Pz.wait(30)
Pz.log({ ev = "switch_off_scroll", zoom = core:getZoom(0), tz = core:getNextZoom(0, 0), nz = core:getNextZoom(0, 1) })
core:setOptionZoom(true) core:zoomOptionChanged(true) Pz.wait(60)
Pz.log({ ev = "switch_on", zoom = core:getZoom(0), tz = core:getNextZoom(0, 0), enabled = core:isZoomEnabled(), min = core:getMinZoom(), max = core:getMaxZoom() })
if not Pz.suite then Pz.done() end
