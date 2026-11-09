-- Pan key and aiming (a copy of the machinery of aiming_grid.lua; parts below replace the grid):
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
    if aim == "rmb" then Pz.mouseButton(3, true) elseif aim == "ctrl" then Pz.key("ctrl", true)
    elseif aim == "pan" then Pz.key("z", true)
    elseif aim == "panrmb" then Pz.key("z", true) Pz.mouseButton(3, true) end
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
    if aim == "rmb" then Pz.mouseButton(3, false) elseif aim == "ctrl" then Pz.key("ctrl", false)
    elseif aim == "pan" then Pz.key("z", false)
    elseif aim == "panrmb" then Pz.key("z", false) Pz.mouseButton(3, false) end
    Pz.wait(15)
    recording = false
    Pz.rec(nil)
    Pz.log({ ev = "end", tag = tag })
    if p:isDead() then Pz.log({ ev = "player_dead", tag = tag }) end
end
local safeCell = cell      -- (a pcall around code that yields is not allowed in the game's Lua: a failing cell ends the script)


core:addKeyBinding(KeybindId.PAN_CAMERA, Keyboard.KEY_Z, 0, false, false, false)
Pz.log({ ev = "pan_bound", key = core:getKey(KeybindId.PAN_CAMERA) })
core:setOptionPanCameraWhileAiming(false)
Pz.tpHold(C.x, C.y, 0, 45)
Pz.wait(60)
-- the pan key held (pointer to the world north-east, 330 pixels), every key direction, walk and run key: the player must walk at the walk and run lines facing its move direction
for _, gait in ipairs({ "walk", "run" }) do
    for _, k in ipairs(ORDER) do safeCell("pankey", "bare", "pan", gait, "NE", 330, k) end
end
-- the pan key and the right button together
for _, k in ipairs({ "NE", "SW", "NW", "SE" }) do safeCell("pankey", "bare", "panrmb", "walk", "NE", 330, k) end
Pz.log({ ev = "grid_done" })
Pz.done()
