-- Interact key (E): tap and hold against a window, a door and a low fence. The key is pressed for N updates (3 = a tap, 20 = a tap that is held a little,
-- 29 and 31 straddle the half second at 60 updates per second, 45 and 130 are holds); the player has walked into the obstacle first and stands still.
-- Each trial is recorded at every update under its tag. Places are those of terrain2.lua (the house whose east wall is the west edge of x = 10725).
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local EAST = { "s", "d" }
local SETTLE = 60
local PRESS = { 3, 20, 29, 31, 45, 130 }

local function stand(x, y)
    Pz.tpHold(x, y, 0, 60, 6)
    Pz.wait(SETTLE)
    M.quiet(false)
    Pz.tpHold(x, y, 0, 15, 6)
    Pz.wait(10)
end

local function face_obstacle(keys)
    M.hold(keys, true)
    Pz.wait(40)
    M.release(keys)
    Pz.wait(40)
end

local function press_e(tag, updates, probe)
    Pz.rec(tag)
    Pz.log({ ev = "press", tag = tag, updates = updates, x = p:getX(), y = p:getY(), state = Pz.call(p, "getCurrentStateName"), pre = probe and probe() or nil })
    Pz.key("e", true)
    Pz.wait(updates)
    Pz.key("e", false)
    Pz.wait(150)
    Pz.log({ ev = "press_end", tag = tag, x = p:getX(), y = p:getY(), state = Pz.call(p, "getCurrentStateName"), post = probe and probe() or nil })
    Pz.rec(nil)
end

-- window on the west edge of x = 10725 at y = 10266 (outside to the west)
local function windows()
    local sq = getCell():getGridSquare(10725, 10266, 0)
    local w = sq:getWindow()
    local function state() return { open = Pz.call(w, "IsOpen"), locked = Pz.call(w, "isLocked"), barricaded = Pz.call(w, "isBarricaded") } end
    for _, n in ipairs(PRESS) do
        if Pz.call(w, "IsOpen") then Pz.call(w, "ToggleWindow", p) Pz.wait(30) end
        stand(10723.5, 10266.5)
        face_obstacle(EAST)
        press_e("win_closed_e" .. n, n, function() return state() end)
    end
    for _, n in ipairs(PRESS) do
        if not Pz.call(w, "IsOpen") then Pz.call(w, "ToggleWindow", p) Pz.wait(30) end
        stand(10723.5, 10266.5)
        face_obstacle(EAST)
        press_e("win_open_e" .. n, n, function() return state() end)
    end
end

-- the door on the north edge of 10722, 10275 (south of it is the inside)
local function doorAt(sq, north)
    local objs = sq and sq:getObjects()
    for i = 0, (objs and objs:size() or 0) - 1 do
        local o = objs:get(i)
        if instanceof(o, "IsoDoor") and o:getNorth() == north then return o end
    end
    return nil
end

local function doors()
    local sq = getCell():getGridSquare(10722, 10275, 0)
    local d = doorAt(sq, true)
    if not d then Pz.log({ ev = "door_missing" }) return end
    local function state() return { open = Pz.call(d, "IsOpen"), locked = Pz.call(d, "isLocked") } end
    for _, n in ipairs(PRESS) do
        stand(10722.5, 10273.5)
        face_obstacle({ "s", "a" })
        press_e("door_e" .. n, n, function() return state() end)
    end
end

-- the low railing on the west edge of x = 10725 at y = 10275 (walk in from the west)
local function fence()
    for _, n in ipairs(PRESS) do
        stand(10723.5, 10275.5)
        face_obstacle(EAST)
        press_e("fence_e" .. n, n)
    end
end

windows()
doors()
fence()
Pz.done()
