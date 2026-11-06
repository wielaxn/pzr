-- Physics 1: acceleration, coasting, braking and turning of driven vehicles (client oracle, stock solo world). Speed comes only from the engine:
-- the client ignores a script's request for a speed.
local P = Pz.lib("plib.lua")
local p = Pz.player()
local R = P.ROAD
local function short(name) return name:gsub("Base%.", "") end

local function start_on_road(name)
    Pz.tpHold(R.x0 + 2, R.y - 4, 0, 20, 14)
    P.clearVehicles(nil)
    Pz.wait(10)
    local veh = P.spawn_straight(name, R.x0 + 2, R.y)
    P.board(veh, p)
    return veh
end

-- hold W until the speed reaches `kmh` (or `cap` updates), then let go
local function reach(tag, veh, kmh, cap)
    P.drive(tag, veh, { "w" }, cap or 1500, function() return veh:getCurrentSpeedKmHour() >= kmh end)
end

local function accel(name)
    local veh = start_on_road(name)
    Pz.log({ ev = "info", name = name, mass = veh:getMass(), pow = veh:getEnginePower(), maxs = veh:getMaxSpeed(), run = veh:isEngineRunning(), head = P.heading(veh) })
    local x0 = veh:getX()
    P.drive("acc_" .. short(name), veh, { "w" }, 1800, function() return veh:getX() - x0 > R.x1 - R.x0 - 22 end)
    P.drive("accbrk_" .. short(name), veh, { "space" }, 500, function() return veh:getCurrentSpeedKmHour() < 0.3 end)
    P.leave(veh)
end

local function coast(name, kmh)
    local veh = start_on_road(name)
    reach("coastup_" .. short(name) .. "_" .. kmh, veh, kmh)
    P.drive("coast_" .. short(name) .. "_" .. kmh, veh, {}, 420, function() return veh:getCurrentSpeedKmHour() < 0.3 end)
    P.leave(veh)
end

local function brake(name, kmh, key)
    local veh = start_on_road(name)
    reach("brkup_" .. short(name) .. "_" .. kmh .. key, veh, kmh)
    P.drive("brk_" .. key .. "_" .. short(name) .. "_" .. kmh, veh, { key }, 600, function() return veh:getCurrentSpeedKmHour() < 0.3 end)
    P.leave(veh)
end

local function turn(name, kmh, key)
    Pz.tpHold(10800, 9405, 0, 30, 20)
    local fx, fy = P.find_free_run(40, 10770, 10835, 9386, 9432)
    Pz.log({ ev = "turn_site", x = fx, y = fy })
    Pz.tpHold(fx + 2, fy - 3, 0, 20, 14)
    P.clearVehicles(nil)
    Pz.wait(10)
    local veh = P.spawn_straight(name, fx + 2, fy)
    P.board(veh, p)
    reach("turnup_" .. short(name) .. "_" .. kmh, veh, kmh, 600)
    P.drive("turn_" .. key .. "_" .. short(name) .. "_" .. kmh, veh, { key }, 420)
    P.leave(veh)
end

local tests = {}
local function add(label, fn) tests[#tests + 1] = { label, fn } end
for _, n in ipairs({ "Base.CarNormal", "Base.SmallCar", "Base.SportsCar", "Base.StepVan" }) do add("accel " .. n, function() accel(n) end) end
for _, k in ipairs({ 20, 40, 60, 80 }) do
    add("brake space " .. k, function() brake("Base.CarNormal", k, "space") end)
    add("brake s " .. k, function() brake("Base.CarNormal", k, "s") end)
end
add("coast 40", function() coast("Base.CarNormal", 40) end)
for _, n in ipairs({ "Base.SmallCar", "Base.StepVan", "Base.SportsCar" }) do add("brake space 40 " .. n, function() brake(n, 40, "space") end) end
for _, k in ipairs({ 10, 20, 30 }) do add("turn a " .. k, function() turn("Base.CarNormal", k, "a") end) end
add("turn d 20", function() turn("Base.CarNormal", 20, "d") end)
for _, n in ipairs({ "Base.SmallCar", "Base.StepVan" }) do add("turn a 20 " .. n, function() turn(n, 20, "a") end) end
return tests
