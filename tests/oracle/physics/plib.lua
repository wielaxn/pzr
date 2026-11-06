-- Shared helpers of the physics scripts (client motion oracle; loaded with Pz.lib("plib.lua")). Public Lua API only.
-- A vehicle is driven through real key presses (W gas, S reverse, A and D steer, space brake) after the player is put in the driver seat.
if PzPlib then return PzPlib end
local M = {}
local L = Pz.lib("lib.lua")
M.quiet = L.quiet

local ROAD_ROWS = 3   -- a "lane" for a run is a row whose neighbours on both sides are street too

local function isStreet(x, y)
    local sq = getCell():getGridSquare(x, y, 0)
    if not sq then return nil end
    local f = sq:getFloor()
    local s = f and f:getSprite()
    local n = s and s:getName()
    if not n then return false end
    return n:find("street") ~= nil
end

-- scan the street squares of rows y0..y1 between x0 and x1 by walking the player along; returns a table [y][x] = true
function M.scan(x0, x1, y0, y1, step)
    local grid = {}
    for y = y0, y1 do grid[y] = {} end
    for cx = x0, x1, step do
        Pz.tpHold(cx + math.floor(step / 2), math.floor((y0 + y1) / 2), 0, 15, 12)
        for y = y0, y1 do
            for x = cx, math.min(cx + step - 1, x1) do
                if isStreet(x, y) then grid[y][x] = true end
            end
        end
    end
    return grid
end

-- the longest east-west run of squares whose rows y-1, y, y+1 are all street: returns y, xfrom, xto
function M.longestEastWest(grid, x0, x1, y0, y1)
    local best = { len = 0 }
    for y = y0 + 1, y1 - 1 do
        local start = nil
        for x = x0, x1 + 1 do
            local ok = grid[y][x] and grid[y - 1][x] and grid[y + 1][x]
            if ok and not start then start = x end
            if (not ok) and start then
                if x - start > best.len then best = { len = x - start, y = y, from = start, to = x - 1 } end
                start = nil
            end
        end
    end
    return best
end

function M.spawn(name, x, y, dir)
    local sq = getCell():getGridSquare(x, y, 0)
    local veh = addVehicleDebug(name, dir or IsoDirections.E, nil, sq)
    if veh then M.made[#M.made + 1] = veh end
    return veh
end

-- fill the tank, charge the battery, make the player the driver, start the engine and wait for it to run
function M.board(veh, p)
    local tank = veh:getPartById("GasTank")
    if tank then tank:setContainerContentAmount(tank:getContainerCapacity()) end
    local bat = veh:getPartById("Battery")
    if bat and bat:getInventoryItem() then bat:getInventoryItem():setUsedDelta(1.0) end
    Pz.call(veh, "enter", 0, p)
    Pz.wait(30)
    Pz.call(veh, "setHotwired", true)
    Pz.call(veh, "tryStartEngine", true)
    local n = 0
    while not veh:isEngineRunning() and n < 400 do Pz.wait(1) n = n + 1 end
    Pz.wait(30)
    return veh:isEngineRunning()
end

local function v3(v, f) local out = Vector3f.new() v[f](v, out) return out end

-- one row about the vehicle (one per update)
function M.row(tag, veh, extra)
    local lv = veh:getLinearVelocity(Vector3f.new())
    local fw = v3(veh, "getForwardVector")
    local r = { ev = "v", tag = tag, x = veh:getX(), y = veh:getY(), z = veh:getZ(), spd = veh:getCurrentSpeedKmHour(),
        lvx = lv:x(), lvy = lv:y(), lvz = lv:z(), fx = fw:x(), fy = fw:y(), fz = fw:z(),
        thr = Pz.call(veh, "getThrottle"), st = Pz.call(veh, "getCurrentSteering"), brk = Pz.call(veh, "isBraking"),
        gear = Pz.call(veh, "getTransmissionNumber"), rpm = Pz.call(veh, "getEngineSpeed"),
        gas = Pz.call(veh, "isGasPedalPressed"), ms = getTimestampMs() }
    if extra then for k, v in pairs(extra) do r[k] = v end end
    Pz.log(r)
end

function M.hold(keys) for _, k in ipairs(keys) do Pz.key(k, true) end end
function M.release(keys) for i = #keys, 1, -1 do Pz.key(keys[i], false) end end

-- hold `keys` for `n` updates (or until `stop()` is true), one row per update
function M.drive(tag, veh, keys, n, stop)
    M.hold(keys)
    for i = 1, n do
        M.row(tag, veh)
        Pz.wait(1)
        if stop and stop() then break end
    end
    M.release(keys)
end


-- the road found by explore2 (east-west street, rows 9461 to 9465, free of buildings), a grass field north of it
M.ROAD = { y = 9463, x0 = 10840, x1 = 10940 }   -- the street, rows 9461 to 9465; a car is turned to face east exactly before a drive
M.FIELD = { x = 10790, y = 9395, w = 45, h = 30 }

M.made = {}
function M.clearVehicles(except)
    for _, v in ipairs(M.made) do pcall(function() v:permanentlyRemove() end) end
    M.made = {}
end

-- put the player on foot beside the spot, clear the world's vehicles, spawn `name` facing east at (x, y), settle and board
function M.setup(name, x, y, dir)
    local p = Pz.player()
    Pz.tpHold(x, y - 3, 0, 20, 14)
    M.clearVehicles(nil)
    Pz.wait(10)
    local veh = M.spawn(name, x, y, dir)
    Pz.wait(90)
    M.board(veh, p)
    return veh
end

function M.release_all() for _, k in ipairs({ "w", "a", "s", "d", "space", "shift" }) do Pz.key(k, false) end end

-- run each test in its own thread so that an error in one is logged and the next still runs
function M.sequence(tests)
    for _, t in ipairs(tests) do
        Pz.log({ ev = "test_begin", name = t[1] })
        local co = Pz.spawn(t[2])
        while coroutine.status(co) ~= "dead" do Pz.wait(1) end
        M.release_all()
        Pz.log({ ev = "test_end", name = t[1] })
        Pz.wait(5)
    end
end

-- the condition of every part of a vehicle: { [id] = condition }
function M.parts(veh)
    local out = {}
    for i = 0, veh:getPartCount() - 1 do
        local part = veh:getPartByIndex(i)
        out[part:getId()] = part:getCondition()
    end
    return out
end

-- the heading of a vehicle in degrees (0 east, positive towards south) from its forward vector
function M.heading(veh)
    local fw = Vector3f.new()
    veh:getForwardVector(fw)
    return math.deg(math.atan2(fw:z(), fw:x()))
end

-- turn a vehicle at rest to face `want` degrees (0 east) by setting its angles; tries both signs and keeps the better; returns the error left
function M.align(veh, want)
    want = want or 0
    local function err() return M.heading(veh) - want end
    local e0 = err()
    local ax, ay, az = veh:getAngleX(), veh:getAngleY(), veh:getAngleZ()
    Pz.log({ ev = "align", e0 = e0, ax = ax, ay = ay, az = az })
    veh:setAngles(ax, ay - e0, az)
    Pz.wait(20)
    local e1 = err()
    if math.abs(e1) > math.abs(e0) * 0.5 then
        veh:setAngles(veh:getAngleX(), veh:getAngleY() + 2 * e0, veh:getAngleZ())
        Pz.wait(20)
    end
    local e2 = err()
    Pz.log({ ev = "align_end", e1 = e1, e2 = e2 })
    return e2
end

-- spawn facing east and respawn (up to `tries` times) until the heading is within `tol` degrees of east: the debug spawn leaves a random yaw of a few degrees
function M.spawn_straight(name, x, y, tol, tries)
    for k = 1, tries or 8 do
        local veh = M.spawn(name, x, y)
        Pz.wait(90)
        local e = M.heading(veh)
        if math.abs(e) <= (tol or 0.8) then return veh, k, e end
        Pz.log({ ev = "respawn", name = name, k = k, e = e })
        pcall(function() veh:permanentlyRemove() end)
        Pz.wait(20)
    end
    local veh = M.spawn(name, x, y)
    Pz.wait(90)
    return veh, 0, M.heading(veh)
end

-- a run of `len` squares eastward, `clear` squares free of objects (floor only) and unblocked, searched in a window; returns x, y or nil
function M.find_free_run(len, x0, x1, y0, y1)
    for y = y0, y1 do
        local run = 0
        for x = x0, x1 do
            local sq = getCell():getGridSquare(x, y, 0)
            local free = sq and sq:isFree(false)
            if free then run = run + 1 else run = 0 end
            if run >= len then return x - len + 1, y end
        end
    end
    return nil
end

function M.leave(veh)
    local p = Pz.player()
    Pz.call(veh, "exit", p)
    Pz.wait(60)
end

PzPlib = M
return M
