-- Aiming grid: how fast the player moves, and which way it faces, when the aim input (right mouse button, or the aim key) is held and the player
-- moves in a direction that differs from the direction it faces. Stock client, solo world, open field (tests/oracle/motion/lib.lua).
--   equipment  bare hands, a handgun (Base.Pistol), a baseball bat (Base.BaseballBat)
--   aim input  right mouse button / the aim key (left control) / nothing
--   mouse      the eight compass directions of the WORLD (in screen terms: NW up, NE right, SE down, SW left, N up-right, E down-right, S down-left, W up-left)
--              at 330 pixels (and 150 pixels in a part) from the window centre; keys: the eight directions of the keyboard
--   gait       walk (no key), run (shift), sprint (alt)
-- One record tag per cell: g_<part>_<equip>_<aim>_<gait>_m<mouse>_k<keys>. Every update of the cell is logged by the mod (position, forward direction,
-- animation angle, variables, flags); an "x" event per update adds the strafing flag, the animation variables "aim" and "Weapon", and the attack flag.
-- Events: "cell" (start of a cell), "keys" (the movement keys go down), "end". The checker is tests/oracle/player/aiming/check_aiming.py.
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local C = M.CENTRE
local core = getCore()
local inv = p:getInventory()

local SETTLE = 45          -- updates between the press of the aim input and the movement keys (the turn to the mouse finishes)
local REC = 120            -- updates the movement keys are held
local PARTS = nil          -- nil: all parts; or a set such as { baseline = true }
local function want(name) return PARTS == nil or PARTS[name] end

local DIRS = {            -- keys, world move direction
    NW = { { "w" }, -1, -1 }, NE = { { "d" }, 1, -1 }, SE = { { "s" }, 1, 1 }, SW = { { "a" }, -1, 1 },
    N = { { "w", "d" }, 0, -1 }, E = { { "s", "d" }, 1, 0 }, S = { { "s", "a" }, 0, 1 }, W = { { "w", "a" }, -1, 0 },
}
local ORDER = { "NW", "NE", "SE", "SW", "N", "E", "S", "W" }
local MOUSE_UNIT = {     -- screen unit vectors of the eight world directions (isometric 2:1)
    NW = { 0, -1 }, NE = { 1, 0 }, SE = { 0, 1 }, SW = { -1, 0 },
    N = { 2 / math.sqrt(5), -1 / math.sqrt(5) }, E = { 2 / math.sqrt(5), 1 / math.sqrt(5) },
    S = { -2 / math.sqrt(5), 1 / math.sqrt(5) }, W = { -2 / math.sqrt(5), -1 / math.sqrt(5) },
}
local function mousePos(name, dist)
    local u = MOUSE_UNIT[name]
    if not u then      -- "p<degrees>": a screen direction by angle, 0 = right, 90 = down
        local a = math.rad(tonumber(string.sub(name, 2)))
        u = { math.cos(a), math.sin(a) }
    end
    return math.floor(640 + u[1] * dist + 0.5), math.floor(360 + u[2] * dist + 0.5)
end

-- kind: item type and whether the secondary hand holds it too (two-handed grip)
local KINDS = {
    handgun = { "Base.Pistol", false }, bat = { "Base.BaseballBat", true }, bat1 = { "Base.BaseballBat", false },
    knife = { "Base.KitchenKnife", false }, rifle = { "Base.HuntingRifle", true }, axe = { "Base.Axe", true },
}
local items = {}
local function item(kind)
    if kind == "bare" then return nil end
    if not items[kind] then
        items[kind] = instanceItem(KINDS[kind][1])
        inv:AddItem(items[kind])
    end
    return items[kind]
end
local function equip(kind)
    Pz.call(p, "setPrimaryHandItem", nil)
    Pz.call(p, "setSecondaryHandItem", nil)
    local it = item(kind)
    if it then
        Pz.call(p, "setPrimaryHandItem", it)
        if KINDS[kind][2] then Pz.call(p, "setSecondaryHandItem", it) end
    end
end

-- per-update extra record
local recording, curTag = false, nil
Pz.spawn(function()
    while true do
        if recording then
            Pz.log({
                ev = "x", tag = curTag, strafing = Pz.call(p, "isStrafing"), aimvar = p:getVariableBoolean("aim"), weapon = p:getVariableString("Weapon"),
                attacking = Pz.call(p, "isAttacking"), mx = getMouseX(), my = getMouseY(), turning90 = p:getVariableBoolean("isTurning90"),
                backwards = Pz.call(p, "isAnimatingBackwards"), shoving = p:getVariableBoolean("bShoveAiming"),
            })
        end
        Pz.wait(1)
    end
end)

local STARTBACK = { walk = 1.5, run = 3.5, sprint = 4.5 }
local GAITKEY = { walk = {}, run = { "shift" }, sprint = { "alt" } }

-- one cell. aim: "rmb" | "ctrl" | "none"
local function cell(part, equipKind, aim, gait, mouseName, dist, keyName, noteExtra)
    local tag = string.format("g_%s_%s_%s_%s_m%s%d_k%s", part, equipKind, aim, gait, mouseName, dist, keyName)
    local d = DIRS[keyName]
    local len = math.sqrt(d[2] * d[2] + d[3] * d[3])
    local back = STARTBACK[gait]
    local sx, sy = C.x - d[2] / len * back, C.y - d[3] / len * back
    equip(equipKind)
    Pz.tpHold(sx, sy, 0, 45)
    Pz.wait(20)
    local mx, my = mousePos(mouseName, dist)
    Pz.mouse(mx, my)
    Pz.wait(5)
    curTag = tag
    Pz.log({ ev = "cell", tag = tag, part = part, equip = equipKind, aim = aim, gait = gait, mouse = mouseName, dist = dist, keys = keyName, mx = mx, my = my,
             move = { d[2], d[3] }, weight = inv:getCapacityWeight(), click = noteExtra and noteExtra.click or nil })
    Pz.rec(tag)
    recording = true
    if aim == "rmb" then Pz.mouseButton(3, true) elseif aim == "ctrl" then Pz.key("ctrl", true) end
    Pz.wait(SETTLE)
    local keys = {}
    for _, k in ipairs(GAITKEY[gait]) do keys[#keys + 1] = k end
    for _, k in ipairs(d[1]) do keys[#keys + 1] = k end
    Pz.log({ ev = "keys", tag = tag })
    M.hold(keys, true)
    if noteExtra and noteExtra.click then
        Pz.wait(noteExtra.click)
        Pz.mouseButton(1, true)
        Pz.wait(4)
        Pz.mouseButton(1, false)
        Pz.wait(REC - noteExtra.click - 4)
    else
        Pz.wait(REC)
    end
    M.release(keys)
    Pz.log({ ev = "release", tag = tag })
    Pz.wait(10)
    if aim == "rmb" then Pz.mouseButton(3, false) elseif aim == "ctrl" then Pz.key("ctrl", false) end
    Pz.wait(15)
    recording = false
    Pz.rec(nil)
    Pz.log({ ev = "end", tag = tag })
    if p:isDead() then Pz.log({ ev = "player_dead", tag = tag }) end
end
local safeCell = cell      -- (a pcall around code that yields is not allowed in the game's Lua: a failing cell ends the script)

local function opt(name)
    return Pz.call(core, name)
end
Pz.log({ ev = "setup", panOption = opt("getOptionPanCameraWhileAiming"), toggleAim = opt("getOptionToggleToAim"), toggleRun = opt("getOptionToggleToRun"),
         toggleSprint = opt("getOptionToggleToSprint"), dblTap = opt("getOptionDblTapJogToSprint"), zoom = core:getZoom(0) })
core:setOptionPanCameraWhileAiming(false)          -- the camera stays on the player: the mouse pixel is a fixed offset from the player on the screen
Pz.tpHold(C.x, C.y, 0, 45)
Pz.wait(60)

local EQUIP = { "bare", "handgun", "bat" }

-- part 1: no aim input at all, every key direction, walk and run (the mouse at the world east: it must change nothing)
if want("baseline") then
    for _, e in ipairs(EQUIP) do
        for _, gait in ipairs({ "walk", "run" }) do
            for _, k in ipairs(ORDER) do safeCell("baseline", e, "none", gait, "E", 330, k) end
        end
    end
end
-- part 2: right mouse button held, walk, every mouse direction x every key direction, handgun then bat (the bare-hands grid is the motion oracle's `aim` group);
-- bare hands only for the two facings of the old measurement (client-rates G5: mouse at the screen right = NE, screen up = NW)
if want("rmbwalk") then
    for _, m in ipairs({ "NE", "NW" }) do
        for _, k in ipairs(ORDER) do safeCell("rmbwalk", "bare", "rmb", "walk", m, 330, k) end
    end
    for _, e in ipairs({ "handgun", "bat" }) do
        for _, m in ipairs(ORDER) do
            for _, k in ipairs(ORDER) do safeCell("rmbwalk", e, "rmb", "walk", m, 330, k) end
        end
    end
end
-- part 3: the same with the run key
if want("rmbrun") then
    for _, m in ipairs({ "NE", "NW" }) do
        for _, k in ipairs(ORDER) do safeCell("rmbrun", "bare", "rmb", "run", m, 330, k) end
    end
    for _, e in ipairs({ "handgun", "bat" }) do
        for _, m in ipairs(ORDER) do
            for _, k in ipairs(ORDER) do safeCell("rmbrun", e, "rmb", "run", m, 330, k) end
        end
    end
end
-- part 4: the aim key (left control) is the same input; two mouse directions; bare and handgun
if want("ctrl") then
    for _, e in ipairs({ "bare", "handgun" }) do
        for _, m in ipairs({ "E", "NW" }) do
            for _, k in ipairs(ORDER) do safeCell("ctrl", e, "ctrl", "walk", m, 330, k) end
        end
    end
end
-- part 5: sprint key with the right button
if want("sprint") then
    for _, e in ipairs(EQUIP) do
        for _, k in ipairs(ORDER) do safeCell("sprint", e, "rmb", "sprint", "E", 330, k) end
    end
end
-- part 6: the mouse near the player (150 pixels), bare hands, walk
if want("near") and PARTS ~= nil then
    for _, m in ipairs(ORDER) do
        for _, k in ipairs(ORDER) do safeCell("near", "bare", "rmb", "walk", m, 150, k) end
    end
end
-- part 7: the camera pan on (the stock option), bare hands, walk, two mouse directions
if want("pan") and PARTS ~= nil then
    core:setOptionPanCameraWhileAiming(true)
    Pz.wait(30)
    for _, m in ipairs({ "NE", "W" }) do
        for _, k in ipairs(ORDER) do safeCell("pan", "bare", "rmb", "walk", m, 330, k) end
    end
    core:setOptionPanCameraWhileAiming(false)
    Pz.wait(30)
end
-- part 7a: finer angles: the mouse every 30 degrees around the player on the screen, the key W (screen up); bare hands and handgun, walk
if want("fine") then
    for _, e in ipairs({ "bare", "handgun" }) do
        for phi = 0, 330, 30 do safeCell("fine", e, "rmb", "walk", "p" .. phi, 330, "NW") end
    end
end
-- part 7b: other weapon kinds (the animation set differs by the weapon kind): mouse NE, walk, every key direction
if want("types") then
    for _, e in ipairs({ "bat1", "knife", "rifle", "axe" }) do
        for _, k in ipairs(ORDER) do safeCell("types", e, "rmb", "walk", "NE", 330, k) end
    end
end
-- part 7c: an attack (left click) in the middle of the walk with the right button held: bat and handgun, keys toward the facing and away from it
if want("attack") then
    for _, e in ipairs({ "bat", "handgun" }) do
        for _, k in ipairs({ "NE", "SW", "NW", "SE" }) do safeCell("attack", e, "rmb", "walk", "NE", 330, k, { click = 40 }) end
    end
end
-- part 8: sneaking (the crouch key toggles it) with the right button, bare hands and handgun, walk and run
if want("sneak") then
    for _, e in ipairs({ "bare", "handgun" }) do
        Pz.key("c", true) Pz.wait(3) Pz.key("c", false) Pz.wait(10)
        Pz.log({ ev = "sneak_on", sneaking = Pz.call(p, "isSneaking") })
        for _, gait in ipairs({ "walk", "run" }) do
            for _, k in ipairs({ "NW", "NE", "SE", "SW" }) do safeCell("sneak", e, "rmb", gait, "NE", 330, k) end
            for _, k in ipairs({ "NE", "SW" }) do safeCell("sneak", e, "none", gait, "NE", 330, k) end
        end
        Pz.key("c", true) Pz.wait(3) Pz.key("c", false) Pz.wait(10)
        Pz.log({ ev = "sneak_off", sneaking = Pz.call(p, "isSneaking") })
    end
end

-- part 9: the Nimble level (the strafe variable's gain) and a heavy load (the strafe variable's floor), bare hands, mouse NE, toward and across the facing
if want("nimble") then
    for _, lvl in ipairs({ 0, 5, 10 }) do
        Pz.call(p, "setPerkLevelDebug", Perks.Nimble, lvl)
        Pz.wait(5)
        Pz.log({ ev = "nimble", level = Pz.call(p, "getPerkLevel", Perks.Nimble) })
        for _, k in ipairs({ "NE", "NW", "SW" }) do safeCell("nimble" .. lvl, "bare", "rmb", "walk", "NE", 330, k) end
    end
    Pz.call(p, "setPerkLevelDebug", Perks.Nimble, 0)
end
if want("load") then
    for i = 1, 9 do inv:AddItem(instanceItem("Base.Axe")) end
    Pz.wait(10)
    for _, k in ipairs({ "NE", "NW", "SW" }) do safeCell("load", "bare", "rmb", "walk", "NE", 330, k) end
    for _, k in ipairs({ "NE", "SW" }) do safeCell("load", "bare", "none", "walk", "NE", 330, k) end
    Pz.call(inv, "RemoveAll", "Base.Axe")
    Pz.wait(10)
end

equip("bare")
core:setOptionPanCameraWhileAiming(true)
Pz.log({ ev = "grid_done" })
Pz.done()
