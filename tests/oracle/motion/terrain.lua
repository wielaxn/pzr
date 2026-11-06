-- Stairs, fences, windows and walls on the stock map near the solo spawn (Muldraugh): the player walks, runs, sprints or sneaks into them and every
-- update is recorded under a tag. Places were found by scanning the loaded squares: stairs of three squares along y at x 10771, a fence on the west
-- edge of x 10725 (y 10275 and 10276), windows on the same street. Quiet world: no zombie may reach the player (a downed player voids the run).
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local TAP_UPDATES = 3
local SETTLE = 90
local STAIRS = { x = 10771.5, south_y = 10172.5, north_y = 10159.5, tiles = 12 }
local FENCE_W = { x = 10725, y = 10275.5 }
local WINDOW_SQUARES = { { 10725, 10266 }, { 10725, 10272 } }
local GAITS = { walk = {}, run = { "shift" }, sprint = { "alt" } }
local NORTH, SOUTH, EAST = { "w", "d" }, { "s", "a" }, { "s", "d" }

local function joined(a, b)
    local out = {}
    for _, k in ipairs(a) do out[#out + 1] = k end
    for _, k in ipairs(b) do out[#out + 1] = k end
    return out
end

local function tap(key) Pz.key(key, true) Pz.wait(TAP_UPDATES) Pz.key(key, false) end

local function sneak(on)
    if Pz.call(p, "isSneaking") ~= on then tap("c") Pz.wait(40) end
end

local function stand_at(x, y)
    Pz.tpHold(x, y, 0, 60, 6)
    Pz.wait(SETTLE)
    M.quiet(false)
end

-- hold the keys for `updates` updates, recording under `tag`; `presses` maps an update number to a key tapped then
local function push(tag, keys, updates, presses)
    Pz.rec(tag)
    Pz.wait(20)
    Pz.log({ ev = "press", tag = tag, keys = keys, x = p:getX(), y = p:getY(), z = p:getZ() })
    M.hold(keys, true)
    for i = 1, updates do
        Pz.wait(1)
        if presses and presses[i] then tap(presses[i]) end
    end
    M.release(keys)
    Pz.log({ ev = "release", tag = tag, x = p:getX(), y = p:getY(), z = p:getZ(), state = Pz.call(p, "getCurrentStateName") })
    Pz.wait(60)
    Pz.rec(nil)
end

-- stairs: up from the south end and down again, up from the north end and down again, by gait
local function stairs()
    for _, name in ipairs({ "walk", "run", "sprint", "sneak" }) do
        local gait = name == "sneak" and {} or GAITS[name]
        sneak(name == "sneak")
        for _, side in ipairs({ { "S", STAIRS.south_y, NORTH, SOUTH }, { "N", STAIRS.north_y, SOUTH, NORTH } }) do
            stand_at(STAIRS.x, side[2])
            push("stairs_" .. name .. "_from" .. side[1], joined(gait, side[3]), 330)
            Pz.log({ ev = "stairs_top", gait = name, side = side[1], z = p:getZ() })
            push("stairs_" .. name .. "_back" .. side[1], joined(gait, side[4]), 330)
        end
        sneak(false)
    end
end

-- the squares the climbing trials use: what the game says about their edges
local function describe_edges()
    stand_at(FENCE_W.x - 5.5, FENCE_W.y)
    for _, s in ipairs(WINDOW_SQUARES) do
        local sq = getCell():getGridSquare(s[1], s[2], 0)
        local w = sq and sq:getWindow()
        Pz.log({ ev = "window_square", x = s[1], y = s[2], has_window = w ~= nil, north = Pz.call(w, "getNorth"), open = Pz.call(w, "IsOpen"),
            locked = Pz.call(w, "isLocked"), smashed = Pz.call(w, "isSmashed"), barricaded = Pz.call(w, "isBarricaded"),
            hopW = sq and sq:has(IsoFlagType.HoppableW), hopN = sq and sq:has(IsoFlagType.HoppableN) })
    end
    local sq = getCell():getGridSquare(FENCE_W.x, math.floor(FENCE_W.y), 0)
    Pz.log({ ev = "fence_square", x = FENCE_W.x, y = FENCE_W.y, loaded = sq ~= nil, hopW = sq and sq:has(IsoFlagType.HoppableW), hopN = sq and sq:has(IsoFlagType.HoppableN) })
end

-- a low fence: into it by walking, by running, by sprinting, and then with the interact and the space key pressed at the fence
local function fence()
    local x0 = FENCE_W.x - 5.5
    for _, name in ipairs({ "walk", "run", "sprint" }) do
        stand_at(x0, FENCE_W.y)
        push("fence_" .. name, joined(GAITS[name], EAST), 300)
    end
    for _, key in ipairs({ "e", "space", "q", "f" }) do
        stand_at(x0, FENCE_W.y)
        push("fence_walk_" .. key, joined({}, EAST), 360, { [200] = key })
        stand_at(x0, FENCE_W.y)
        push("fence_run_" .. key, joined({ "shift" }, EAST), 300, { [120] = key })
    end
end

-- windows on the west edge of x 10725: closed (walk into it), opened with the game's own toggle (walk into it, key at the sill)
local function windows()
    for _, s in ipairs(WINDOW_SQUARES) do
        local sq = getCell():getGridSquare(s[1], s[2], 0)
        local w = sq and sq:getWindow()
        if w then
            local tag = "window_" .. s[2]
            stand_at(s[1] - 5.5, s[2] + 0.5)
            push(tag .. "_closed", EAST, 240)
            if not Pz.call(w, "IsOpen") then Pz.call(w, "ToggleWindow", p) end
            Pz.log({ ev = "window_opened", y = s[2], open = Pz.call(w, "IsOpen") })
            Pz.wait(30)
            for _, key in ipairs({ "e", "space" }) do
                stand_at(s[1] - 5.5, s[2] + 0.5)
                push(tag .. "_open_" .. key, EAST, 420, { [200] = key })
            end
        end
    end
end

-- the first run of WALL_RUN squares whose north edge blocks (no window, nothing hoppable) with free ground for 3 squares south of each, within SCAN_RADIUS
-- of the spawn; returns the first square's x, the row y and the run length
local WALL_RUN, SCAN_RADIUS = 9, 45
local function find_wall()
    local cx, cy = math.floor(STAIRS.x), math.floor(STAIRS.south_y)
    local function wallAt(x, y)
        local sq = getCell():getGridSquare(x, y, 0)
        if not (sq and sq:has(IsoFlagType.collideN)) or sq:getWindow() or sq:has(IsoFlagType.HoppableN) then return false end
        for k = 1, 3 do
            local south = getCell():getGridSquare(x, y + k, 0)
            if not (south and south:isFree(false)) then return false end
        end
        return true
    end
    for y = cy - SCAN_RADIUS, cy + SCAN_RADIUS do
        local run = 0
        for x = cx - SCAN_RADIUS, cx + SCAN_RADIUS do
            run = wallAt(x, y) and run + 1 or 0
            if run >= WALL_RUN then return x - run + 1, y, run end
        end
    end
    return nil
end

-- a wall as the client resolves it: head-on and diagonally into a long wall (walking slides along it)
local function wall()
    local x, y, run = find_wall()
    Pz.log({ ev = "wall_found", x = x, y = y, run = run })
    if not x then return end
    for _, name in ipairs({ "walk", "run" }) do
        stand_at(x + 1.5, y + 3.5)
        push("wall_" .. name .. "_N", joined(GAITS[name], NORTH), 200)
        stand_at(x + 1.5, y + 3.5)
        push("wall_" .. name .. "_NE", joined(GAITS[name], { "d" }), 200)
    end
end

describe_edges()
stairs()
wall()
fence()
windows()
if not Pz.suite then Pz.done() end
