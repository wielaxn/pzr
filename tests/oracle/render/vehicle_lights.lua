-- Vehicle lights at night (spec/render/lighting.md Li25; run by tools/oracle/client_motion.py with the physics helpers):
--   PZR_CLIENT_LOCK_POLL_S=0.2 python3 tools/oracle/resource_guard.py run --role lighting -- python3 tools/oracle/client_motion.py --accept-tos --label vlights \
--       --script tests/oracle/render/vehicle_lights.lua --extra-lua tests/oracle/physics/plib.lua --seconds 2400
-- The player sits in the driver seat of a car on the street (real boarding, engine started). The exterior colour is overridden to black at alpha 1 (so the ground reads 0
-- and only light sources show) and the ambient value to 0. For each state one `lightmap` row lists every square within SCAN_RADIUS of the car whose light is not 0,
-- as "x,y,r,g,b;" with the colour components in bytes, with the car's position and forward vector. Public Lua API only.
local P = Pz.lib("plib.lua")
local p = Pz.player()
local R = P.ROAD
local SCAN_RADIUS = 40
local SETTLE_UPDATES = 90

local function applyClimate()
    local cm = getClimateManager()
    pcall(function()
        local c = cm:getClimateFloat(ClimateManager.FLOAT_AMBIENT)
        c:setEnableOverride(true) c:setOverride(0.0, 1)
        local n = cm:getClimateFloat(ClimateManager.FLOAT_NIGHT_STRENGTH)
        n:setEnableOverride(true) n:setOverride(1.0, 1)
        local col = cm:getClimateColor(ClimateManager.COLOR_GLOBAL_LIGHT)
        local info = ClimateColorInfo.new()
        info:setExterior(0, 0, 0, 1) info:setInterior(1, 1, 1, 1)
        col:setEnableOverride(true) col:setOverride(info, 1)
    end)
end

local function settle(n) for _ = 1, n do applyClimate() Pz.wait(1) end end

local function byte(v) return math.floor(v * 255) end

-- the squares outside the picture have no light reading (-1), so the view is zoomed out to the largest factor first
local function zoomOut()
    for _ = 1, 8 do
        pcall(function() getCore():doZoomScroll(0, 1) end)
        Pz.wait(20)
    end
end

local function lightmap(tag, veh, extra)
    local vx, vy = veh:getX(), veh:getY()
    local fw = Vector3f.new()
    veh:getForwardVector(fw)
    local cx, cy = math.floor(vx), math.floor(vy)
    local parts, n, unread = {}, 0, 0
    for y = cy - SCAN_RADIUS, cy + SCAN_RADIUS do
        for x = cx - SCAN_RADIUS, cx + SCAN_RADIUS do
            local sq = getCell():getGridSquare(x, y, 0)
            if sq then
                local ok, c = pcall(function() return sq:getLightInfo(0) end)
                if ok and c then
                    local r, g, b = byte(c:getR()), byte(c:getG()), byte(c:getB())
                    if r < 0 then unread = unread + 1 end
                    if r > 0 or g > 0 or b > 0 then n = n + 1 parts[n] = x .. "," .. y .. "," .. r .. "," .. g .. "," .. b end
                end
            end
        end
    end
    local row = { ev = "lightmap", tag = tag, vx = vx, vy = vy, fx = fw:x(), fy = fw:z(), speed = veh:getCurrentSpeedKmHour(), engine = veh:isEngineRunning(),
        head = veh:getHeadlightsOn(), n = n, unread = unread, squares = table.concat(parts, ";") }
    if extra then for k, v in pairs(extra) do row[k] = v end end
    Pz.log(row)
end

local function lights(veh, head, windows)
    Pz.call(veh, "setHeadlightsOn", head)
    Pz.call(veh, "setWindowLightsOn", windows)
    Pz.call(veh, "updateLights")
end

local function report(tag, veh)
    local ids = {}
    for i = 0, veh:getPartCount() - 1 do
        local part = veh:getPartByIndex(i)
        local id = part:getId()
        if id:find("Headlight") or id == "Battery" or id == "Engine" then ids[#ids + 1] = id .. "=" .. tostring(part:getCondition()) end
    end
    Pz.log({ ev = "vehicle", tag = tag, parts = table.concat(ids, ","), lights = Pz.call(veh, "getLightCount"), canEmit = Pz.call(veh, "getHeadlightCanEmmitLight"),
        battery = Pz.call(veh, "getBatteryCharge"), mass = veh:getMass() })
end

-- states at rest on the street: the car is made facing each direction in turn (the debug spawn leaves a few degrees of yaw; the row has the measured forward vector)
local STREET = { x = R.x0 + 30, y = R.y }
local FIELD_EAST = { x = 10666, y = 9311 }      -- the empty 29 by 29 field of the vision scenes, east edge: a car facing west has the field ahead
local FIELD_WEST = { x = 10638, y = 9311 }
local function at_rest(name, dirs, site, label)
    site = site or STREET
    for _, dirName in ipairs(dirs) do
        Pz.tpHold(site.x, site.y - 4, 0, 20, 14)
        P.clearVehicles(nil)
        Pz.wait(10)
        local veh = P.spawn(name, site.x, site.y, IsoDirections[dirName])
        Pz.wait(90)
        P.board(veh, p)
        zoomOut()
        report(name .. "_" .. dirName, veh)
        local tag = (label or "") .. name .. "_" .. dirName
        lights(veh, false, false)
        settle(SETTLE_UPDATES)
        lightmap("off_" .. tag, veh)
        lights(veh, true, false)
        settle(SETTLE_UPDATES)
        lightmap("head_" .. tag, veh)
        lights(veh, false, true)
        settle(SETTLE_UPDATES)
        lightmap("window_" .. tag, veh)
        lights(veh, true, true)
        settle(SETTLE_UPDATES)
        lightmap("both_" .. tag, veh)
        Pz.key("space", true)
        settle(SETTLE_UPDATES)
        lightmap("brake_" .. tag, veh)
        Pz.key("space", false)
        lights(veh, false, false)
        P.leave(veh)
    end
end

-- the headlights with one bulb removed (condition 0) and with a weak battery
local function parts_test()
    Pz.tpHold(R.x0 + 30, R.y - 4, 0, 20, 14)
    P.clearVehicles(nil)
    Pz.wait(10)
    local veh = P.spawn_straight("Base.CarNormal", R.x0 + 30, R.y)
    P.board(veh, p)
    zoomOut()
    lights(veh, false, false)
    settle(SETTLE_UPDATES)
    lightmap("parts_off", veh)
    lights(veh, true, false)
    settle(SETTLE_UPDATES)
    lightmap("parts_all", veh)
    for _, id in ipairs({ "HeadlightLeft", "HeadlightRight", "HeadlightRearLeft", "HeadlightRearRight" }) do
        local part = veh:getPartById(id)
        if part then
            local was = part:getCondition()
            part:setCondition(0)
            Pz.call(veh, "updateLights")
            settle(SETTLE_UPDATES)
            lightmap("broken_" .. id, veh, { was = was })
            part:setCondition(was)
        end
    end
    local bat = veh:getPartById("Battery")
    if bat and bat:getInventoryItem() then
        for _, charge in ipairs({ 0.5, 0.2, 0.05 }) do
            bat:getInventoryItem():setUsedDelta(charge)
            settle(SETTLE_UPDATES)
            lightmap("battery_" .. charge, veh, { charge = charge })
        end
    end
    P.leave(veh)
end

-- the headlights while driving: a few speeds, headed east
local function driving(name)
    Pz.tpHold(R.x0 + 2, R.y - 4, 0, 20, 14)
    P.clearVehicles(nil)
    Pz.wait(10)
    local veh = P.spawn_straight(name, R.x0 + 2, R.y)
    P.board(veh, p)
    zoomOut()
    lights(veh, true, false)
    for _, kmh in ipairs({ 5, 20, 40 }) do
        P.drive("accel_" .. kmh, veh, { "w" }, 1500, function() return veh:getCurrentSpeedKmHour() >= kmh end)
        P.hold({ "w" })
        settle(5)
        lightmap("driving_" .. name .. "_" .. kmh, veh)
        P.release({ "w" })
    end
    P.leave(veh)
end

local tests = {
    { "rest CarNormal", function() at_rest("Base.CarNormal", { "E", "S", "N", "SE" }) end },
    { "field CarNormal W", function() at_rest("Base.CarNormal", { "W" }, FIELD_EAST, "field_") end },
    { "field CarNormal E", function() at_rest("Base.CarNormal", { "E" }, FIELD_WEST, "field_") end },
    { "field SportsCar W", function() at_rest("Base.SportsCar", { "W" }, FIELD_EAST, "field_") end },
    { "rest SmallCar", function() at_rest("Base.SmallCar", { "E" }) end },
    { "rest StepVan", function() at_rest("Base.StepVan", { "E" }) end },
    { "rest SportsCar", function() at_rest("Base.SportsCar", { "E" }) end },
    { "rest PickUpVan", function() at_rest("Base.PickUpVan", { "E" }) end },
    { "parts", parts_test },
    { "driving", function() driving("Base.CarNormal") end },
}
return tests
