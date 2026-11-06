-- Physics exploration 1: where are roads near the spawn, and how does a script put the player into a vehicle and drive it.
local M = Pz.lib("lib.lua")
M.quiet()
Pz.rec("explore")
local p = Pz.player()
local px, py = math.floor(p:getX()), math.floor(p:getY())
Pz.log({ ev = "start", x = p:getX(), y = p:getY(), z = p:getZ() })

-- floor map of 160 x 160 squares around the player: R street, G natural, O other floor, . not loaded
local function floorName(sq)
    local f = sq and sq:getFloor()
    if not f then return nil end
    local s = f:getSprite()
    return s and s:getName() or nil
end
local rows = {}
local counts = {}
for y = py - 80, py + 80 do
    local row = {}
    for x = px - 80, px + 80 do
        local sq = getCell():getGridSquare(x, y, 0)
        local n = floorName(sq)
        local ch = "."
        if n then
            local pre = n:match("^[^_]*_[^_]*_?[^_]*") or n
            counts[pre] = (counts[pre] or 0) + 1
            if n:find("street") then ch = "R" elseif n:find("natural") then ch = "G" else ch = "O" end
        end
        row[#row + 1] = ch
    end
    rows[#rows + 1] = table.concat(row)
end
Pz.log({ ev = "floormap", x0 = px - 80, y0 = py - 80, rows = rows })
local cl = {}
for k, v in pairs(counts) do cl[#cl + 1] = { k, v } end
table.sort(cl, function(a, b) return a[2] > b[2] end)
Pz.log({ ev = "floorcounts", c = cl })

-- stage 2: a car on the nearest free grass or street square east of the player, boarding and driving
local function findFree(x0, y0)
    for r = 3, 30 do
        for dx = -r, r do
            local sq = getCell():getGridSquare(x0 + dx, y0 + r, 0)
            if sq and sq:isFree(false) and not sq:getRoom() then return sq end
        end
    end
end
local sq = findFree(px, py)
Pz.log({ ev = "sq", ok = sq ~= nil, x = sq and sq:getX(), y = sq and sq:getY() })
if sq then
    local veh = addVehicleDebug("Base.CarNormal", IsoDirections.E, nil, sq)
    Pz.log({ ev = "spawned", ok = veh ~= nil, mass = veh and veh:getMass(), id = veh and veh:getId() })
    Pz.wait(60)
    if veh then
        Pz.log({ ev = "pos", x = veh:getX(), y = veh:getY(), spd = veh:getCurrentSpeedKmHour(), maxspd = veh:getMaxSpeed() })
        local part = veh:getPartById("GasTank")
        part:setContainerContentAmount(part:getContainerCapacity())
        veh:getPartById("Battery"):getInventoryItem():setUsedDelta(1.0)
        Pz.log({ ev = "enter", r = tostring(Pz.call(veh, "enter", 0, p)) })
        Pz.wait(30)
        Pz.log({ ev = "boarded", vehicle = p:getVehicle() ~= nil, drv = veh:getDriver() ~= nil, st = Pz.call(p, "getCurrentStateName") })
        Pz.call(veh, "setHotwired", true)
        Pz.call(veh, "tryStartEngine", true)
        for i = 1, 120 do
            if i % 10 == 0 then Pz.log({ ev = "eng", i = i, state = tostring(veh:getEngineState()), run = veh:isEngineRunning() }) end
            Pz.wait(1)
        end
        Pz.key("w", true)
        for i = 1, 240 do
            local lv = veh:getLinearVelocity(Vector3f.new())
            Pz.log({ ev = "drv", i = i, x = veh:getX(), y = veh:getY(), spd = veh:getCurrentSpeedKmHour(), thr = Pz.call(veh, "getThrottle"), gas = Pz.call(veh, "isGasPedalPressed"),
                brk = Pz.call(veh, "isBraking"), steer = Pz.call(veh, "getCurrentSteering"), gear = Pz.call(veh, "getTransmissionNumber"), eng = Pz.call(veh, "getEngineSpeed"),
                lvx = lv:x(), lvy = lv:y(), lvz = lv:z(), ax = Pz.call(veh, "getAngleX"), ay = Pz.call(veh, "getAngleY"), az = Pz.call(veh, "getAngleZ") })
            Pz.wait(1)
        end
        Pz.key("w", false)
        Pz.key("space", true) Pz.wait(120) Pz.key("space", false)
        Pz.log({ ev = "after_brake", spd = veh:getCurrentSpeedKmHour(), brk = Pz.call(veh, "isBraking") })
    end
end
Pz.done()
