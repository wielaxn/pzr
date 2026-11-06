-- Physics 2: collisions (a driven vehicle into a parked vehicle, into a standing zombie) and edge cases (flip, overlap spawn, leaving a rolling car).
local P = Pz.lib("plib.lua")
local p = Pz.player()
local R = P.ROAD
local function short(name) return name:gsub("Base%.", "") end
local function health() return p:getBodyDamage():getOverallBodyHealth() end

local function ahead(veh, dist, dy)
    local fw = Vector3f.new()
    veh:getForwardVector(fw)
    local n = math.sqrt(fw:x() ^ 2 + fw:z() ^ 2)
    return veh:getX() + fw:x() / n * dist, veh:getY() + fw:z() / n * dist + (dy or 0)
end

local function start_on_road(name)
    Pz.tpHold(R.x0 + 2, R.y - 4, 0, 20, 14)
    P.clearVehicles(nil)
    Pz.wait(10)
    local veh = P.spawn_straight(name, R.x0 + 2, R.y)
    P.board(veh, p)
    return veh
end

-- spawn a mover facing east and board it; then (the mover still at rest, so its heading is known) put `what()` on its line `dist` tiles ahead
local function start_with_obstacle(name, dist, what)
    Pz.tpHold(R.x0 + 2, R.y - 4, 0, 20, 14)
    P.clearVehicles(nil)
    Pz.clearZombies()
    Pz.wait(10)
    local veh = P.spawn_straight(name, R.x0 + 2, R.y)
    P.board(veh, p)
    local ox, oy = ahead(veh, dist)
    local thing = what(ox, oy)
    Pz.wait(90)
    Pz.log({ ev = "obstacle", dist = dist, head = P.heading(veh), vx = veh:getX(), vy = veh:getY(), ox = ox, oy = oy })
    return veh, thing
end

local function changes(pre, post)
    local d = {}
    for k, v in pairs(pre) do if post[k] and post[k] ~= v then d[k] = v - post[k] end end
    return d
end

-- hold W from rest with a parked vehicle `dist` tiles ahead: the impact speed is the speed the engine has made over that run
local function vehicle_hit(mover, target, dist)
    local veh, tgt = start_with_obstacle(mover, dist, function(x, y) return P.spawn(target, math.floor(x), math.floor(y)) end)
    Pz.noGod = dist <= 12
    local pre_t, pre_m, h0 = P.parts(tgt), P.parts(veh), health()
    Pz.log({ ev = "pair", mover = mover, target = target, dist = dist, mass_m = veh:getMass(), mass_t = tgt:getMass(), h0 = h0, tx = tgt:getX(), ty = tgt:getY() })
    local tag = "hit_" .. short(mover) .. "_" .. short(target) .. "_" .. dist
    local impact = nil
    P.hold({ "w" })
    for i = 1, 900 do
        local ex = { tx = tgt:getX(), ty = tgt:getY(), tz = tgt:getZ(), tspd = tgt:getCurrentSpeedKmHour(), hp = health() }
        P.row(tag, veh, ex)
        if not impact and math.abs(veh:getX() - tgt:getX()) < 4 and math.abs(veh:getY() - tgt:getY()) < 3 then impact = i P.release({ "w" }) end
        Pz.wait(1)
        if impact and i - impact > 300 then break end
    end
    P.release({ "w" })
    Pz.log({ ev = "pair_end", tag = tag, impact = impact, h1 = health(), drop_t = changes(pre_t, P.parts(tgt)), drop_m = changes(pre_m, P.parts(veh)), dead = p:isDead() })
    Pz.noGod = false
    P.leave(veh)
end

local function zombie_hit(dist, rep, variant)
    Pz.noGod = (variant == "nogod")
    local veh, z = start_with_obstacle("Base.CarNormal", dist, function(x, y)
        local z = Pz.addZombie(x, y, 0, "Generic01", false)
        if variant == "nowalk" then Pz.call(z, "setCanWalk", false) end
        if variant == "useless" then Pz.call(z, "setUseless", true) end
        return z
    end)
    Pz.track({ z })
    local pre = P.parts(veh)
    local h0 = Pz.call(z, "getHealth")
    local tag = "zhit_" .. variant .. "_" .. dist .. "_" .. rep
    local impact = nil
    P.hold({ "w" })
    for i = 1, 900 do
        local ex = { zx = z:getX(), zy = z:getY(), zz = z:getZ(), zh = Pz.call(z, "getHealth"), zdead = Pz.call(z, "isDead"), zfloor = Pz.call(z, "isOnFloor"),
            zrag = Pz.call(z, "isRagdoll"), zragsim = Pz.call(z, "isRagdollSimulationActive"), zfull = Pz.call(z, "isFullyRagdolling"), zst = Pz.call(z, "getCurrentStateName"),
            zkd = Pz.call(z, "isKnockedDown"), h0 = h0 }
        P.row(tag, veh, ex)
        if not impact and veh:getX() > z:getX() - 2.7 and math.abs(veh:getY() - z:getY()) < 2 then impact = i P.release({ "w" }) end
        Pz.wait(1)
        if impact and i - impact > 420 then break end
    end
    P.release({ "w" })
    Pz.noGod = false
    Pz.log({ ev = "zhit_end", tag = tag, impact = impact, zdead = Pz.call(z, "isDead"), zh = Pz.call(z, "getHealth"), vspd = veh:getCurrentSpeedKmHour(), drop_m = changes(pre, P.parts(veh)) })
    Pz.track({})
    P.leave(veh)
end

-- a row of six zombies across the lane, 1.4 tiles apart, 20 tiles ahead: the car drives through them with the throttle held
local function zombie_pile()
    Pz.noGod = true
    local zs = {}
    local veh = start_with_obstacle("Base.CarNormal", 20, function(x, y)
        for k = -2, 3 do zs[#zs + 1] = Pz.addZombie(x, y + 1.4 * k, 0, "Generic01", false) end
        return zs[1]
    end)
    Pz.track(zs)
    local tag = "zpile"
    P.hold({ "w" })
    local past = nil
    for i = 1, 900 do
        local ex = { dead = 0, floor = 0, rag = 0 }
        for _, z in ipairs(zs) do
            if Pz.call(z, "isDead") then ex.dead = ex.dead + 1 end
            if Pz.call(z, "isOnFloor") then ex.floor = ex.floor + 1 end
            if Pz.call(z, "isRagdoll") then ex.rag = ex.rag + 1 end
        end
        P.row(tag, veh, ex)
        if not past and veh:getX() > zs[1]:getX() + 8 then past = i P.release({ "w" }) end
        Pz.wait(1)
        if past and i - past > 420 then break end
    end
    P.release({ "w" })
    Pz.noGod = false
    Pz.log({ ev = "zpile_end", n = #zs })
    Pz.track({})
    P.leave(veh)
end

-- six zombies around a parked car with the player inside: does the car move or take damage
local function zombies_at_car()
    local veh = start_on_road("Base.CarNormal")
    local pre = P.parts(veh)
    local zs = {}
    for k = 0, 5 do
        local a = k * math.pi / 3
        local z = Pz.addZombie(veh:getX() + 3 * math.cos(a), veh:getY() + 3 * math.sin(a), 0, "Generic01", false)
        zs[#zs + 1] = z
    end
    Pz.track(zs)
    for i = 1, 900 do
        if i % 3 == 0 then P.row("zcar", veh, { nz = #zs }) end
        Pz.wait(1)
    end
    Pz.log({ ev = "zcar_end", drop = changes(pre, P.parts(veh)) })
    Pz.track({})
    Pz.clearZombies()
    P.leave(veh)
end

local function flip(kmh, key, rep)
    local veh = start_on_road("Base.CarNormal")
    P.drive("flipup_" .. kmh .. "_" .. rep, veh, { "w" }, 900, function() return veh:getCurrentSpeedKmHour() >= kmh end)
    local tag = "flip_" .. kmh .. "_" .. key .. "_" .. rep
    P.hold({ key })
    local up_min = 1
    for i = 1, 420 do
        local up = Pz.call(veh, "getUpVectorDot") or 1
        if up < up_min then up_min = up end
        P.row(tag, veh, { up = up, ax = Pz.call(veh, "getAngleX"), ay = Pz.call(veh, "getAngleY"), az = Pz.call(veh, "getAngleZ") })
        Pz.wait(1)
    end
    P.release({ key })
    Pz.log({ ev = "flip_end", tag = tag, up = Pz.call(veh, "getUpVectorDot"), up_min = up_min, z = veh:getZ(), spd = veh:getCurrentSpeedKmHour() })
    P.leave(veh)
end

local function overlap()
    Pz.tpHold(R.x0 + 20, R.y - 4, 0, 20, 14)
    P.clearVehicles(nil)
    local a = P.spawn("Base.CarNormal", R.x0 + 20, R.y)
    local b = P.spawn("Base.CarNormal", R.x0 + 20, R.y)
    for i = 1, 300 do
        Pz.log({ ev = "ov", i = i, ax = a:getX(), ay = a:getY(), az = a:getZ(), bx = b:getX(), by = b:getY(), bz = b:getZ(), as = a:getCurrentSpeedKmHour(), bs = b:getCurrentSpeedKmHour() })
        Pz.wait(1)
    end
end

local function roll_away()
    local veh = start_on_road("Base.CarNormal")
    P.drive("leaveup", veh, { "w" }, 900, function() return veh:getCurrentSpeedKmHour() >= 30 end)
    Pz.call(veh, "exit", p)
    for i = 1, 420 do P.row("leave_post", veh, { drv = veh:getDriver() ~= nil, onveh = p:getVehicle() ~= nil }) Pz.wait(1) end
end

local tests = {}
local function add(label, fn) tests[#tests + 1] = { label, fn } end
for _, d in ipairs({ 4, 8, 14, 26 }) do add("hit car " .. d, function() vehicle_hit("Base.CarNormal", "Base.CarNormal", d) end) end
add("hit small into step", function() vehicle_hit("Base.SmallCar", "Base.StepVan", 14) end)
add("hit step into small", function() vehicle_hit("Base.StepVan", "Base.SmallCar", 14) end)
add("hit car 45", function() vehicle_hit("Base.SportsCar", "Base.StepVan", 40) end)
for _, d in ipairs({ 9, 14, 20, 30 }) do add("zombie nogod" .. d, function() zombie_hit(d, 1, "nogod") end) end
add("zombie nogod14b", function() zombie_hit(14, 2, "nogod") end)
add("zombie pile", zombie_pile)
for _, k in ipairs({ 40, 55 }) do for rep = 1, 2 do add("flip " .. k, function() flip(k, "a", rep) end) end end
add("overlap spawn", overlap)
add("roll away", roll_away)
add("zombies at car", zombies_at_car)
return tests
