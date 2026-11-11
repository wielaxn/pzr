-- Aim ring: the marker the stock draws at the aim point while the player aims. Stock client, solo world, open field (tests/oracle/motion/lib.lua).
-- Every scene holds a state still and asks the runner for a screenshot of the running frame (Pz.shot: the world is NOT paused, a paused world draws no marker),
-- with the interface hidden except in the scenes that test the order against it. The checker is tests/oracle/player/aiming/check_aim_ring.py (pairs of shots).
-- Scenes (tag): s0_noaim, s1_rmb, s2_ctrl, s3_hotbar_rmb (pointer over the hotbar, button), s4_hotbar_ctrl (key; interface visible), a0..a6 (iso_cursor 0..6),
-- z<zoom> (zoom levels), w_<kind> (hands), sneak, night, over_player, edge, p1..p3 (pointer positions), tap (short tap), opts (option values logged).
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local C = M.CENTRE
local core = getCore()
local inv = p:getInventory()
Pz.tpHold(C.x, C.y, 0, 45)
Pz.wait(60)
M.holdHour(12)

local function getter(name) local ok, v = pcall(function() return core[name](core) end) if ok then return v end return "err" end
Pz.log({ ev = "opts", iso_cursor = getter("getIsoCursorVisibility"), showCursorWhileAiming = getter("getOptionShowCursorWhileAiming"),
         reticleMode = getter("getOptionReticleMode"), showAimTexture = getter("getOptionShowAimTexture"), aimTextureIndex = getter("getOptionAimTextureIndex"),
         showReticleTexture = getter("getOptionShowReticleTexture"), reticleTextureIndex = getter("getOptionReticleTextureIndex"),
         showValidTarget = getter("getOptionShowValidTargetReticleTexture"), validTargetIndex = getter("getOptionValidTargetReticleTextureIndex"),
         crosshairTextureIndex = getter("getOptionCrosshairTextureIndex"), maxCrosshairOffset = getter("getOptionMaxCrosshairOffset"),
         reticleCameraZoom = getter("getOptionReticleCameraZoom"), panCameraWhileAiming = getter("getOptionPanCameraWhileAiming"),
         toggleToAim = getter("getToggleToAim"), zoom = core:getZoom(0) })

core:setOptionPanCameraWhileAiming(false)      -- the pan moves the whole picture between two shots: off, so that a pair of shots differs only by the marker
local function hideUi(hidden)
    pcall(function() UIManager.setVisibleAllUI(not hidden) end)
    local ok, ui = pcall(UIManager.getUI)
    if ok and ui then for i = 0, ui:size() - 1 do pcall(function() ui:get(i):setVisible(not hidden) end) end end
end

local function snap(tag, extra)
    Pz.wait(12)
    local r = { ev = "snap", tag = tag, aiming = Pz.call(p, "isAiming"), mx = getMouseX(), my = getMouseY(), zoom = core:getZoom(0),
                iso = core:getIsoCursorVisibility(), strafing = Pz.call(p, "isStrafing"), sneaking = Pz.call(p, "isSneaking"),
                hand = p:getPrimaryHandItem() and p:getPrimaryHandItem():getFullType() or "none" }
    for k, v in pairs(extra or {}) do r[k] = v end
    Pz.log(r)
    Pz.shot(tag)
end

local KINDS = { handgun = { "Base.Pistol", false }, rifle = { "Base.HuntingRifle", true }, bat = { "Base.BaseballBat", true }, knife = { "Base.KitchenKnife", false },
                shotgun = { "Base.Shotgun", true }, axe = { "Base.Axe", true } }
local items = {}
local function equip(kind)
    Pz.call(p, "setPrimaryHandItem", nil)
    Pz.call(p, "setSecondaryHandItem", nil)
    if kind == "bare" then return end
    if not items[kind] then items[kind] = instanceItem(KINDS[kind][1]) inv:AddItem(items[kind]) end
    Pz.call(p, "setPrimaryHandItem", items[kind])
    if KINDS[kind][2] then Pz.call(p, "setSecondaryHandItem", items[kind]) end
end

local function aimOn(how) if how == "rmb" then Pz.mouseButton(3, true) else Pz.key("ctrl", true) end Pz.wait(40) end
local function aimOff(how) if how == "rmb" then Pz.mouseButton(3, false) else Pz.key("ctrl", false) end Pz.wait(30) end

hideUi(true)
Pz.mouse(900, 300) Pz.wait(10)
snap("s0_noaim")
aimOn("rmb") snap("s1_rmb") aimOff("rmb")
snap("s0b_noaim_after")
aimOn("ctrl") snap("s2_ctrl")

-- the pointer at other places (the marker's offset from the pointer, the clip at the window edge)
for _, pt in ipairs({ { "p1", 300, 200 }, { "p2", 1000, 560 }, { "p3", 640, 600 }, { "edge", 1275, 100 }, { "over_player", 640, 316 } }) do
    Pz.mouse(pt[2], pt[3]) Pz.wait(10) snap(pt[1])
end
Pz.mouse(900, 300) Pz.wait(10)

-- the option: the visibility steps 0..6
for n = 0, 6 do core:setIsoCursorVisibility(n) snap("a" .. n) end
core:setIsoCursorVisibility(5)

-- night (the marker is made from the finished picture: lighting does not change it)
Pz.time(2) M.holdHour(2) Pz.wait(30) snap("night") M.holdHour(12) Pz.wait(30)

-- zoom: scroll out and in (the zoom level is logged)
for i, d in ipairs({ 1, 1, -1, -1, -1, -1, -1 }) do core:doZoomScroll(0, d) Pz.wait(150) snap("z" .. i) end
core:doZoomScroll(0, 1) Pz.wait(120) core:doZoomScroll(0, 1) Pz.wait(120) core:doZoomScroll(0, 1) Pz.wait(120)
aimOff("ctrl")

-- the interface: the button over the hotbar does not aim; the key does, and the marker lies under the interface
hideUi(false)
Pz.mouse(640, 690) Pz.wait(10)
aimOn("rmb") snap("s3_hotbar_rmb") aimOff("rmb")
aimOn("ctrl") snap("s4_hotbar_ctrl") aimOff("ctrl")
hideUi(true)
Pz.mouse(900, 300) Pz.wait(10)

-- hands: the reticle replaces the marker for an aimed firearm
for _, kind in ipairs({ "bare", "bat", "knife", "axe", "handgun", "rifle", "shotgun" }) do
    equip(kind) aimOn("rmb") snap("w_" .. kind .. "_rmb", { kind = kind }) aimOff("rmb")
end
equip("handgun") aimOn("ctrl") snap("w_handgun_ctrl") aimOff("ctrl")
equip("bare")

-- sneaking, and a short tap of the button (shorter than the 0.15 s gate: no aim at all)
Pz.call(p, "setSneaking", true) Pz.wait(20)
aimOn("rmb") snap("sneak") aimOff("rmb")
Pz.call(p, "setSneaking", false) Pz.wait(20)
Pz.mouseButton(3, true) Pz.wait(3) Pz.mouseButton(3, false) snap("tap")
Pz.log({ ev = "done" })
Pz.done()
