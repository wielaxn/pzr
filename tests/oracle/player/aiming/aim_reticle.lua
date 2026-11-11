-- Aim reticle: what the stock draws for an aimed firearm instead of the ring (second script of the aim-ring study; first is aim_ring.lua).
-- Scenes (tag): r_iso<n> (iso_cursor n with a handgun), r_aim (showAimTexture on), r_nocross (showReticleTexture off), z05_off / z05_on (zoom 0.5 with reticleCameraZoom off and on),
-- bat_iso0 (the ring's option at 0 with a bat: nothing at all). The shove and the paused world are in aim_ring_misc.lua.
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local C = M.CENTRE
local core = getCore()
local inv = p:getInventory()
Pz.tpHold(C.x, C.y, 0, 45)
Pz.wait(60)
M.holdHour(12)
core:setOptionPanCameraWhileAiming(false)
pcall(function() UIManager.setVisibleAllUI(false) end)
local function snap(tag)
    Pz.wait(60)      -- the reticle's own approach to its target takes a second or so
    Pz.log({ ev = "snap", tag = tag, aiming = Pz.call(p, "isAiming"), mx = getMouseX(), my = getMouseY(), zoom = core:getZoom(0), iso = core:getIsoCursorVisibility(),
             hand = p:getPrimaryHandItem() and p:getPrimaryHandItem():getFullType() or "none" })
    Pz.shot(tag)
end
local gun = instanceItem("Base.Pistol") inv:AddItem(gun)
local bat = instanceItem("Base.BaseballBat") inv:AddItem(bat)
Pz.call(p, "setPrimaryHandItem", gun)
Pz.mouse(900, 300) Pz.wait(10)
Pz.mouseButton(3, true) Pz.wait(40)
for _, n in ipairs({ 5, 0, 2, 6 }) do core:setIsoCursorVisibility(n) snap("r_iso" .. n) end
core:setIsoCursorVisibility(5)
core:setOptionShowAimTexture(true) snap("r_aim") core:setOptionShowAimTexture(false)
core:setOptionShowReticleTexture(false) snap("r_nocross") core:setOptionShowReticleTexture(true)
core:doZoomScroll(0, -1) Pz.wait(60) core:doZoomScroll(0, -1) Pz.wait(60) core:doZoomScroll(0, -1) Pz.wait(60) core:doZoomScroll(0, -1) Pz.wait(60) core:doZoomScroll(0, -1) Pz.wait(120)
snap("z05_off")
core:setOptionReticleCameraZoom(true) snap("z05_on") core:setOptionReticleCameraZoom(false)
Pz.mouseButton(3, false) Pz.wait(30)
core:doZoomScroll(0, 1) Pz.wait(60) core:doZoomScroll(0, 1) Pz.wait(60) core:doZoomScroll(0, 1) Pz.wait(60) core:doZoomScroll(0, 1) Pz.wait(60) core:doZoomScroll(0, 1) Pz.wait(120)
Pz.call(p, "setPrimaryHandItem", bat) Pz.call(p, "setSecondaryHandItem", bat)
core:setIsoCursorVisibility(0)
Pz.mouseButton(3, true) Pz.wait(40) snap("bat_iso0") Pz.mouseButton(3, false) Pz.wait(30)
core:setIsoCursorVisibility(5)
Pz.call(p, "setPrimaryHandItem", nil) Pz.call(p, "setSecondaryHandItem", nil)
Pz.log({ ev = "done" })
Pz.done()
