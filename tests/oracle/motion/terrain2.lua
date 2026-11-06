-- Terrain, second approach: hopping a low fence, climbing through a window, stairs, the distance at which a wall, a door, furniture and a tall fence stop the
-- player, and the leg injuries that falls in bushes leave (and what they do to the speeds). Places on the stock map near the solo spawn (Muldraugh): the house
-- whose east wall is the west edge of x 10725 (railings at y 10275 and 10276, windows at y 10266 and 10272, a door on the north edge of 10722, 10275), the
-- stairs along y at x 10771, the bushes at 10771, 10172, and the open field north of the town (lib.lua's centre). The player starts 1.5 tiles from the
-- obstacle unless a wall is in the way. Every trial is recorded under a tag; the quiet world keeps zombies away.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local SETTLE = 60
local EAST, WEST, NORTH, SOUTH = { "s", "d" }, { "w", "a" }, { "w", "d" }, { "s", "a" }
local GAITS = { walk = {}, run = { "shift" }, sprint = { "alt" } }
local SKIP = Pz.terrainSkip or {}

local function joined(...)
    local out = {}
    for _, list in ipairs({ ... }) do for _, k in ipairs(list) do out[#out + 1] = k end end
    return out
end

local function alive()
    if not M.upright() then Pz.log({ ev = "terrain_player_down", state = Pz.call(p, "getCurrentStateName") }) return false end
    return true
end

local function stand(x, y, z)
    local radius = (z or 0) > 0 and 1 or 6          -- an upper floor has no squares 6 tiles away: the load check would wait for ever
    Pz.tpHold(x, y, z or 0, 60, radius)
    Pz.wait(SETTLE)
    M.quiet(false)
    Pz.tpHold(x, y, z or 0, 15, radius)             -- put it back on the spot: it can drift while it settles
    Pz.wait(10)
end

local function sneak(on)
    if Pz.call(p, "isSneaking") ~= on then
        Pz.key("c", true) Pz.wait(3) Pz.key("c", false) Pz.wait(40)
    end
end

-- hold the keys for `updates` updates under `tag`, then release and wait for any climb or fall to end
local function push(tag, keys, updates, after)
    Pz.rec(tag)
    Pz.wait(10)
    Pz.log({ ev = "push", tag = tag, keys = table.concat(keys, "+"), x = p:getX(), y = p:getY(), z = p:getZ() })
    M.hold(keys, true)
    Pz.wait(updates)
    M.release(keys)
    Pz.wait(after or 80)
    Pz.log({ ev = "push_end", tag = tag, x = p:getX(), y = p:getY(), z = p:getZ(), state = Pz.call(p, "getCurrentStateName") })
    Pz.rec(nil)
end

-- ------------------------------------------------------------------ the low fence (railing on the west edge of x 10725)
local FENCE_ROWS = { 10275.5, 10276.5 }
local function fence()
    for _, y in ipairs(FENCE_ROWS) do
        for _, name in ipairs({ "walk", "run", "sprint" }) do
            stand(10723.5, y)
            push("fence_in_" .. name .. "_" .. math.floor(y), joined(GAITS[name], EAST), 140)
            stand(10726.5, y)
            push("fence_out_" .. name .. "_" .. math.floor(y), joined(GAITS[name], WEST), 140)
        end
        stand(10723.5, y)
        push("fence_in_walk_hold_e_" .. math.floor(y), joined({ "e" }, EAST), 140)
        stand(10723.5, y)
        push("fence_in_run_hold_e_" .. math.floor(y), joined({ "shift", "e" }, EAST), 140)
    end
end

-- ------------------------------------------------------------------ windows (west edge of x 10725 at y 10266 and 10272)
local WINDOW_ROWS = { 10266, 10272 }
local function windowOf(y) return getCell():getGridSquare(10725, y, 0):getWindow() end

local function windows()
    for _, y in ipairs(WINDOW_ROWS) do
        local w = windowOf(y)
        Pz.log({ ev = "window_state", y = y, open = Pz.call(w, "IsOpen"), locked = Pz.call(w, "isLocked"), barricaded = Pz.call(w, "isBarricaded"),
            smashed = Pz.call(w, "isSmashed"), can_climb = Pz.call(w, "canClimbThrough", p) })
        local tag = "window_" .. y
        if Pz.call(w, "IsOpen") then Pz.call(w, "ToggleWindow", p) Pz.wait(30) end            -- closed
        stand(10723.5, y + 0.5)
        push(tag .. "_closed_walk_hold_e", joined({ "e" }, EAST), 140)
        if not Pz.call(w, "IsOpen") then Pz.call(w, "ToggleWindow", p) Pz.wait(30) end        -- open
        Pz.log({ ev = "window_opened", y = y, open = Pz.call(w, "IsOpen") })
        for _, name in ipairs({ "walk", "run", "sprint" }) do
            stand(10723.5, y + 0.5)
            push(tag .. "_open_" .. name, joined(GAITS[name], EAST), 140)
        end
        for _, name in ipairs({ "walk", "run", "sprint" }) do
            stand(10723.5, y + 0.5)
            push(tag .. "_open_" .. name .. "_hold_e", joined(GAITS[name], { "e" }, EAST), 140)
        end
        stand(10726.5, y + 0.5)
        push(tag .. "_open_out_walk_hold_e", joined({ "e" }, WEST), 140)
        stand(10726.5, y + 0.5)
        push(tag .. "_open_out_run_hold_e", joined({ "shift", "e" }, WEST), 140)
    end
end

-- ------------------------------------------------------------------ stairs (along y at x 10771: bottom step y 10167, top step y 10165, upper floor y 10164)
local function stairs()
    local bottom, top, far = { 10771.5, 10168.5, 0 }, { 10771.5, 10163.5, 1 }, { 10771.5, 10160.5, 1 }
    stand(top[1], top[2], top[3])
    local farSquare = getCell():getGridSquare(10771, 10160, 1)
    local hasFar = farSquare ~= nil and farSquare:isFree(false)
    Pz.log({ ev = "stairs_far_square", exists = farSquare ~= nil, free = hasFar })
    for _, name in ipairs({ "walk", "run", "sprint", "sneak" }) do
        sneak(name == "sneak")
        local gait = (name == "sneak") and {} or GAITS[name]
        for rep = 1, 2 do
            stand(bottom[1], bottom[2], bottom[3])
            push("stairs_up_" .. name .. "_" .. rep, joined(gait, NORTH), 330, 60)
            stand(top[1], top[2], top[3])
            push("stairs_down_" .. name .. "_" .. rep, joined(gait, SOUTH), 330, 60)
            if hasFar then
                stand(far[1], far[2], far[3])
                push("stairs_down_far_" .. name .. "_" .. rep, joined(gait, SOUTH), 330, 60)
            end
        end
        sneak(false)
    end
end

-- ------------------------------------------------------------------ what stops the player: probes of {tag, start x, y, keys, what is ahead}
local PROBES = {
    { "wall_east", 10720.5, 10271.5, EAST, "the west face of the exterior wall at x 10725 (edge x = 10725)" },
    { "wall_west", 10727.5, 10269.5, WEST, "the same wall from outside (edge x = 10725)" },
    { "wall_north", 10723.5, 10271.5, NORTH, "an interior wall on the north edge of y 10268 (edge y = 10268)" },
    { "wall_south", 10724.5, 10273.5, SOUTH, "a wall on the north edge of y 10275 (edge y = 10275)" },
    { "furniture_north", 10722.5, 10272.5, NORTH, "a low table on the square y 10270 (edge y = 10271)" },
    { "furniture_north2", 10724.5, 10272.5, NORTH, "a television table on the square y 10269 (edge y = 10270)" },
    { "tall_fence_east", 10726.5, 10270.5, EAST, "a tall fence on the west edge of x 10728 (edge x = 10728)" },
}
local function collisions()
    for _, probe in ipairs(PROBES) do
        for _, name in ipairs({ "walk", "run", "sprint" }) do
            stand(probe[2], probe[3])
            Pz.log({ ev = "probe", tag = probe[1] .. "_" .. name, ahead = probe[5] })
            push(probe[1] .. "_" .. name, joined(GAITS[name], probe[4]), 150, 100)
        end
    end
end

-- the door on the north edge of 10722, 10275: walked into closed, then with the interact key held (it opens the door), then walked and run through if it is open.
-- (Calling the door's own toggle from a script thread resumes the thread from inside itself and breaks the run: the door is only read.)
local function door()
    local sq = getCell():getGridSquare(10722, 10275, 0)
    local d = sq and sq:getDoor(true)
    if not d then Pz.log({ ev = "door_missing" }) return end
    Pz.log({ ev = "door_state", open = Pz.call(d, "IsOpen"), locked = Pz.call(d, "isLocked"), barricaded = Pz.call(d, "isBarricaded") })
    stand(10722.5, 10273.5)
    push("door_closed_walk", joined({}, SOUTH), 150, 100)
    stand(10722.5, 10273.5)
    push("door_walk_hold_e", joined({ "e" }, SOUTH), 200, 100)
    Pz.log({ ev = "door_after_e", open = Pz.call(d, "IsOpen") })
    if Pz.call(d, "IsOpen") then
        stand(10722.5, 10273.5)
        push("door_open_walk", joined({}, SOUTH), 150, 100)
        stand(10722.5, 10273.5)
        push("door_open_run", joined({ "shift" }, SOUTH), 150, 100)
    end
end

-- ------------------------------------------------------------------ falls in bushes and the leg injuries they leave
local BUSH = { 10771.5, 10172.5 }
local BUMP_TRIALS = 8
local MEASURE_AFTER = { [1] = true, [2] = true, [4] = true, [6] = true, [8] = true }       -- falls after which the walk and run speeds are read in the field
local FIELD_WALK_TILES = 8

local function bodySnapshot(tag)
    local parts = p:getBodyDamage():getBodyParts()
    local out = {}
    for i = 0, parts:size() - 1 do
        local bp = parts:get(i)
        local pain, scratch, deep = Pz.call(bp, "getPain") or 0, Pz.call(bp, "getScratchTime") or 0, Pz.call(bp, "getDeepWoundTime") or 0
        if Pz.call(bp, "HasInjury") or pain > 0.01 or scratch > 0 or deep > 0 then
            out[#out + 1] = { part = tostring(Pz.call(bp, "getType")), pain = pain, scratch = scratch, cut = Pz.call(bp, "getCutTime"), deep = deep,
                health = Pz.call(bp, "getHealth"), bleeding = Pz.call(bp, "getBleedingTime") }
        end
    end
    Pz.log({ ev = "body", tag = tag, parts = out, walk_injury = Pz.call(p, "getVariableFloat", "WalkInjury", -99), run = Pz.call(p, "getVariableFloat", "RunSpeed", -99),
        walk = Pz.call(p, "getVariableFloat", "WalkSpeed", -99), tod = getGameTime():getTimeOfDay(), day = getGameTime():getDay(), dead = Pz.call(p, "isDead") })
end

-- the speeds on the open field's north arm with the injuries (walk, run, sprint, 8 tiles each)
local function injuredSpeeds(label, gaits)
    for _, name in ipairs(gaits or { "walk", "run", "sprint" }) do
        if not alive() then return end
        Pz.tpHold(C.x, C.y, 0, 60)
        Pz.wait(SETTLE)
        M.quiet(false)
        M.run(label .. "_" .. name, joined(GAITS[name], NORTH), FIELD_WALK_TILES, 900, p:getX(), p:getY())
    end
end

local function bushFalls()
    bodySnapshot("before_falls")
    for i = 1, BUMP_TRIALS do
        if not alive() then return false end
        Pz.tpHold(BUSH[1], BUSH[2], 0, 60, 6)
        Pz.wait(30)
        push("bush_sprint_" .. i, joined(GAITS.sprint, NORTH), 260, 120)
        bodySnapshot("after_fall_" .. i)
        if MEASURE_AFTER[i] then injuredSpeeds("hurt" .. i, { "walk", "run" }) end
    end
    return true
end

-- stand still and watch the injuries heal: a snapshot every SNAP_EVERY updates for MINUTES minutes, the clock of the game in every row
local RECOVERY_MINUTES, SNAP_EVERY = 3, 1200
local function recovery()
    Pz.tpHold(C.x, C.y, 0, 60)
    Pz.wait(SETTLE)
    M.quiet(false)
    Pz.rec("recovery")
    local n0 = Pz.n()
    while Pz.n() - n0 < RECOVERY_MINUTES * 3600 do
        if not alive() then break end
        Pz.wait(SNAP_EVERY)
        bodySnapshot("recovery_" .. (Pz.n() - n0))
    end
    Pz.rec(nil)
end

-- the west arm of the field stopped a walking player 3 tiles from the centre in one world: list what is on those squares (objects, flags, a vehicle on them),
-- then walk west once
local function westArm()
    Pz.tpHold(C.x, C.y, 0, 60)
    Pz.wait(SETTLE)
    M.quiet(false)
    local cell = getCell()
    for dx = -6, -1 do
        local x, y = math.floor(C.x) + dx, math.floor(C.y)
        local sq = Pz.call(cell, "getGridSquare", x, y, 0)
        local objs = {}
        local list = sq and Pz.call(sq, "getObjects")
        for i = 0, (list and list:size() or 0) - 1 do
            local o = list:get(i)
            local sprite = Pz.call(o, "getSprite")
            objs[#objs + 1] = tostring(sprite and Pz.call(sprite, "getName")) .. ":" .. tostring(Pz.call(o, "getObjectName"))
        end
        Pz.log({ ev = "west_square", x = x, y = y, exists = sq ~= nil, free = sq and Pz.call(sq, "isFree", false), vehicle = sq and (Pz.call(sq, "getVehicleContainer") ~= nil),
            objs = table.concat(objs, ";") })
    end
    M.run("west_walk", joined({}, WEST), 7, 900, p:getX(), p:getY())
    Pz.log({ ev = "west_walk_end", x = p:getX(), y = p:getY() })
end

local function walkSpeedBefore() injuredSpeeds("free") end

if not alive() then return end
if not SKIP.fence then fence() end
if not SKIP.windows then windows() end
if not SKIP.stairs then stairs() end
if not SKIP.collisions then collisions() end
if not SKIP.door then door() end
if not SKIP.bush then
    westArm()
    walkSpeedBefore()
    if bushFalls() then
        injuredSpeeds("hurt", { "sprint" })
        recovery()
        injuredSpeeds("later")
    end
end
if not Pz.suite then Pz.done() end
