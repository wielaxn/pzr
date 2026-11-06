-- Navigation research library (written for this project). Prepended by tests/oracle/zombies/navq.py to a block that defines NAVCASES:
--   NAVCASES = { size = 14, level = 0, cases = { { id = "...", things = {{kind=..., x=, y=, dir=, ...}}, queries = {{sx,sy,tx,ty,actor}} } } }
-- For every case the library builds the things in a clear outdoor block, asks the path finder for each query (a zombie, a script-made
-- player or an animal), reads the route length and (server in debug mode) the route's corner points, then removes the things.
-- One JSON line per query, then {"kind":"fin"}. Needs the server in debug mode for the node list (reflection helpers).
Nav = { quiet = true }
local cell = getCell()

function Nav.fieldOf(obj, name)
    local n = getNumClassFields(obj)
    for i = 0, n - 1 do
        local f = getClassField(obj, i)
        if f and tostring(f):find("%." .. name .. "$") then return getClassFieldVal(obj, f) end
    end
end

function Nav.nodes(pf, ox, oy)
    local out = {}
    local ok = pcall(function()
        local path = Nav.fieldOf(pf, "path")
        local nodes = Nav.fieldOf(path, "nodes")
        for i = 0, nodes:size() - 1 do
            local nd = nodes:get(i)
            local x, y, z, fl = Nav.fieldOf(nd, "x"), Nav.fieldOf(nd, "y"), Nav.fieldOf(nd, "z"), Nav.fieldOf(nd, "flags")
            out[#out + 1] = string.format("[%.3f,%.3f,%d,%d]", x - ox, y - oy, z, fl)
        end
    end)
    return out
end

local function sq(x, y, z) return cell:getGridSquare(x, y, z or 0) end

-- plain grass drawn over the ground: it changes nothing for walking
function Nav.groundCover(o)
    -- a dropped item (left by a removed zombie) does not touch walking or routes
    if tostring(o):find("IsoWorldInventoryObject", 1, true) then return true end
    local sp = o:getSprite()
    local nm = sp and sp:getName() or ""
    if nm:sub(1, 13) ~= "e_newgrass_1_" then return false end
    local names = sp:getProperties():getPropertyNames()
    for k = 0, names:size() - 1 do if names:get(k) == "CustomName" then return false end end
    return true
end

function Nav.findBlock(N, z, phase, H)
    H = H or N
    local bot = getOnlinePlayers():get(0)
    local bx, by = math.floor(bot:getX()), math.floor(bot:getY())
    local function clear(ox, oy)
        for x = ox - 1, ox + N do for y = oy - 1, oy + H do
            local s = sq(x, y, 0)
            if not s or not s:isFree(false) or s:getRoom() ~= nil or not s:isOutside() or s:HasTree() then return false end
            local objs = s:getObjects()
            for i = 1, objs:size() - 1 do if not Nav.groundCover(objs:get(i)) then return false end end
        end end
        return true
    end
    local step = phase and 1 or 2
    for r = 0, 80, step do
        for dx = -r, r, step do for dy = -r, r, step do
            local x0, y0 = bx + dx, by + dy
            if (math.abs(dx) == r or math.abs(dy) == r) and (not phase or ((x0 - phase[1]) % 8 == 0 and (y0 - phase[2]) % 8 == 0)) and clear(x0, y0) then return x0, y0 end
        end end
    end
end

-- after objects are taken off a square the path finder's copy of it must be told, or the square stays blocked for it
function Nav.refresh(s)
    pcall(function() s:RecalcProperties() end)
    pcall(function() s:RecalcAllWithNeighbours(true) end)
    pcall(function() s:setSquareChanged() end)
end

-- take whatever is left on a square besides its floor off it
function Nav.sweep(s)
    local objs = s:getObjects()
    for i = objs:size() - 1, 1, -1 do pcall(function() objs:get(i):removeFromSquare() end) end
    Nav.refresh(s)
end

-- tiles used for built things (tile names of the shipped game; found by tile flag scans, see tests/oracle/zombies)
Nav.WALL = { N = "walls_exterior_wooden_01_25", W = "walls_exterior_wooden_01_24" }
Nav.sprites = Nav.sprites or {}

-- named kinds of things: the tile each stands for (tile names of the shipped game, chosen by their flags)
Nav.KINDS = {
    solid = { sprite = "trashcontainers_01_14" },                   -- a solid container: blocks the square
    wardrobe = { sprite = "furniture_storage_01_28" },
    lowtable = { sprite = "furniture_tables_low_01_0" },              -- furniture with the solidtrans flag only
    bed = { sprite = "furniture_bedding_01_0" },
    bush = { sprite = "f_bushes_1_8" },
    lowfence = { N = "fencing_01_1", W = "fencing_01_2" },            -- hoppable fence on an edge
    tallfence = { N = "fencing_01_8", W = "fencing_01_10" },          -- climbable tall fence on an edge
    brokenfence = { N = "fencing_damaged_01_0", W = "fencing_damaged_01_3" },
    cubicle = { N = "location_business_office_generic_01_30" },
    mapwall = { N = "walls_exterior_house_01_5", W = "walls_exterior_house_01_4" },   -- a wall tile of the map (collide flags)
    mapwindow = { N = "walls_exterior_house_01_9", W = "walls_exterior_house_01_8" }, -- a window frame tile of the map
    mapdoorframe = { N = "walls_exterior_house_01_15", W = "walls_exterior_house_01_14" },
    water = { floor = "blends_natural_02_0" },
    -- the six kinds of stairs (bottom, middle, top; going up to the west "W" or the north "N"): the tiles that carry them
    stairsBW = { sprite = "fixtures_stairs_01_64" }, stairsMW = { sprite = "fixtures_stairs_01_65" }, stairsTW = { sprite = "fixtures_stairs_01_66" },
    stairsBN = { sprite = "fixtures_stairs_01_72" }, stairsMN = { sprite = "fixtures_stairs_01_73" }, stairsTN = { sprite = "fixtures_stairs_01_74" },
    bigtree = { tree = "e_redmapleJUMBOXXL_1_0" },
}

-- a window or door as the map builds it: the wall tile with the hole, and the window or door object on the same edge
Nav.COMPOSITE = { windowfull = { "mapwindow", "window" }, doorfull = { "mapdoorframe", "door" }, windowframe = { "mapwindow", "window" } }

function Nav.add(case, ox, oy, t, added)
    local parts = Nav.COMPOSITE[t.kind]
    if parts then
        for _, kind in ipairs(parts) do
            local u = {}
            for key, v in pairs(t) do u[key] = v end
            u.kind = kind
            Nav.add(case, ox, oy, u, added)
        end
        return
    end
    if t.kind == "upperfloor" then
        -- a floor on an upper level (the square is made if it does not exist): the places a route can arrive on after a stairs
        local us = cell:getOrCreateGridSquare(ox + t.x, oy + t.y, t.z or 1)
        local fl = us:addFloor(t.sprite or "floors_interior_tilesandwood_01_40")
        added[#added + 1] = { us, nil, function() pcall(function() fl:removeFromSquare() end) Nav.refresh(us) end }
        us:RecalcAllWithNeighbours(true)
        return
    end
    local k = Nav.KINDS[t.kind]
    if k then
        if k.tree then t = { kind = "tree", x = t.x, y = t.y, z = t.z, sprite = k.tree }
        elseif k.floor then t = { kind = "floor", x = t.x, y = t.y, z = t.z, sprite = k.floor }
        else t = { kind = "sprite", x = t.x, y = t.y, z = t.z, sprite = k.sprite or k[t.dir] } end
    end
    local z = t.z or 0
    local s = sq(ox + t.x, oy + t.y, z)
    if not s then error("no square for " .. t.kind) end
    added.squares = added.squares or {}
    added.orig = added.orig or {}
    if not added.orig[s] then
        local keep = {}
        local objs0 = s:getObjects()
        for i = 0, objs0:size() - 1 do keep[objs0:get(i)] = true end
        added.orig[s] = keep
        added.squares[#added.squares + 1] = s
    end
    local o
    if t.kind == "wall" then
        o = IsoThumpable.new(cell, s, Nav.WALL[t.dir], t.dir == "N", {})
        o:setCanBarricade(false)
        if t.thumpable ~= nil then o:setIsThumpable(t.thumpable) end          -- the piece's own "can be hit" flag (research on the client's zombie)
        if t.health then o:setMaxHealth(t.health) o:setHealth(t.health) end
        s:AddSpecialObject(o)
    elseif t.kind == "block" then
        o = IsoThumpable.new(cell, s, "walls_exterior_wooden_01_27", t.north or false, {})
        o:setBlockAllTheSquare(t.blockall ~= false) o:setCorner(t.corner or false)
        s:AddSpecialObject(o)
    elseif t.kind == "door" then
        o = IsoDoor.new(cell, s, getSprite(t.dir == "N" and "fixtures_doors_01_1" or "fixtures_doors_01_0"), t.dir == "N")
        s:AddSpecialObject(o)
        if t.open then o:ToggleDoorSilent() end
        if t.locked then o:setLocked(true) end
        if t.barricade then
            local b = IsoBarricade.AddBarricadeToObject(o, t.barricade == "a")
            if not b or not o:isBarricaded() then error("barricade failed") end
        end
    elseif t.kind == "window" then
        o = IsoWindow.new(cell, s, getSprite(t.dir == "N" and "fixtures_windows_01_1" or "fixtures_windows_01_0"), t.dir == "N")
        s:AddSpecialObject(o)
        local who = getOnlinePlayers():get(0)
        if t.state == "open" then o:ToggleWindow(who) end
        if t.state == "smashed" then o:setSmashed(true) end
        if t.state == "broken_open" then o:setSmashed(true) o:ToggleWindow(who) end
        if t.state == "locked" then o:setIsLocked(true) end
        if t.state == "permalocked" then o:setPermaLocked(true) end
        if t.state == "barricaded_a" or t.state == "barricaded_b" then
            local b = IsoBarricade.AddBarricadeToObject(o, t.state == "barricaded_a")
            if not b or not o:isBarricaded() then error("barricade failed") end
        end
        if t.state == "open" and not o:isOpen() then error("window did not open") end
    elseif t.kind == "sprite" then
        -- any tile of the game put on the square as a plain object (flags come from the tile)
        o = IsoObject.new(cell, s, t.sprite)
        s:AddTileObject(o)
        added[#added + 1] = { s, o, function() o:removeFromSquare() Nav.refresh(s) end }
        s:RecalcAllWithNeighbours(true)
        return
    elseif t.kind == "floor" then
        o = s:getFloor()
        t.old = o:getSpriteName()
        o:setSprite(getSprite(t.sprite)) o:setSpriteFromName(t.sprite)
        added[#added + 1] = { s, nil, function() o:setSpriteFromName(t.old) end }
        s:RecalcAllWithNeighbours(true)
        return
    elseif t.kind == "tree" then
        o = IsoTree.new(s, t.sprite or "vegetation_trees_01_8")
        s:AddTileObject(o)
        added[#added + 1] = { s, o, function() o:removeFromSquare() Nav.refresh(s) end }
        s:RecalcAllWithNeighbours(true)
        return
    elseif t.kind == "fire" then
        o = IsoFire.new(cell, s, true, 100, 100000, false)
        s:AddSpecialObject(o)
    elseif t.kind == "campfire" or t.kind == "campfire_lit" then
        local lo = SCampfireSystem.instance:addCampfire(s)
        if t.kind == "campfire_lit" then
            lo.isLit = true
            lo.fuelAmt = 200
            pcall(function() lo:changeSprite() end)
            pcall(function() lo:saveData() end)
        end
        added[#added + 1] = { s, nil, function()
            pcall(function() SCampfireSystem.instance:removeCampfire(lo) end)
            Nav.sweep(s)
        end }
        s:RecalcAllWithNeighbours(true)
        return
    elseif t.kind == "plant" then
        local pl = SFarmingSystem.instance:newLuaObjectOnSquare(s)
        pl:initNew()
        pl:seed("Carrots")
        pl:addObject()
        added[#added + 1] = { s, nil, function()
            pcall(function() SFarmingSystem.instance:removePlant(pl) end)
            Nav.sweep(s)
        end }
        s:RecalcAllWithNeighbours(true)
        return
    elseif t.kind == "zombie_at" or t.kind == "player_at" then
        local who = newActor(t.kind == "player_at" and "player" or "zombie", ox + t.x, oy + t.y, z)
        if t.kind == "zombie_at" then pcall(function() who:setUseless(true) end) pcall(function() who:setStateEventDelayTimer(1e9) end) end
        added[#added + 1] = { s, nil, function() pcall(function() who:removeFromWorld() who:removeFromSquare() end) end }
        return
    elseif t.kind == "fire2" then
        IsoFireManager.StartFire(cell, s, true, 1000)
        added[#added + 1] = { s, nil, function() pcall(function() IsoFireManager.RemoveBurningCharacter(nil) end) Nav.sweep(s) end }
        s:RecalcAllWithNeighbours(true)
        return
    elseif t.kind == "vehicle" then
        local v = addVehicleDebug(t.script or "Base.CarNormal", t.facing and IsoDirections[t.facing] or IsoDirections.N, 0, s)
        added.vehicles = added.vehicles or {}
        added.vehicles[#added.vehicles + 1] = v
        added[#added + 1] = { s, nil, function() v:permanentlyRemove() end }
        s:RecalcAllWithNeighbours(true)
        return
    else
        error("unknown thing " .. tostring(t.kind))
    end
    added[#added + 1] = { s, o }
    s:RecalcAllWithNeighbours(true)
end

-- animals: the type name is also the kind ("cow", "chicken", "sheep", "pig", ...); the animal is made through the game's animal definition
-- of that type (its first breed, or the breed given as kind "cow:2"), the way the shipped code spawns one. An animal made from names alone has no
-- definition and breaks the server's update.
function newActor(kind, x, y, z)
    local atype, breed = kind:match("^(%a+):?(%d*)$")
    if atype and atype ~= "player" and atype ~= "zombie" then
        local d = AnimalDefinitions.getDef(atype)
        local br = d:getBreeds():get(tonumber(breed) or 0)
        local a = addAnimal(cell, x, y, z, atype, br)
        if a then
            a:setX(x + 0.5) a:setY(y + 0.5) a:setZ(z)
            if Nav.quiet then pcall(function() a:setUseless(true) end) end
        end
        return a
    end
    if kind == "player" then
        local p = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), x, y, z)
        p:setX(x + 0.5) p:setY(y + 0.5) p:setZ(z)
        return p
    end
    local list = addZombiesInOutfit(x, y, z, 1, "Generic01", 0, false, false, false, false, false, false, 1.0)
    local zz = list and list:get(0)
    if zz then zz:setX(x + 0.5) zz:setY(y + 0.5) zz:setZ(z) end
    -- a zombie that can see a player asks for a route to it by itself and overwrites the probe's request: `quiet` stops that
    if zz and Nav.quiet then pcall(function() zz:setUseless(true) end) end
    return zz
end
Nav.newActor = newActor

local function finishQuery(st, res, ticks)
    local pf, actor, q, c = st.pf, st.actor, st.q, st.case
    local len = -1
    pcall(function() len = pf:getPathLength() end)
    local nodes = Nav.nodes(pf, st.ox, st.oy)
    st.emit(string.format('{"kind":"query","id":"%s","qi":%d,"sx":%s,"sy":%s,"tx":%s,"ty":%s,"actor":"%s","result":"%s","ticks":%d,"len":%.3f,"nodes":[%s]}',
        c.id, st.qi, q[1], q[2], q[3], q[4], q[5] or "zombie", res, ticks, len, table.concat(nodes, ",")))
    pcall(function() actor:removeFromWorld() actor:removeFromSquare() end)
    st.actor = nil
end

-- what a square holds after building: the floor's flags and the classes of the other objects, so a run can be checked against what was meant
function Nav.describe(s)
    local parts = {}
    local objs = s:getObjects()
    for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local sp = o:getSprite()
        local cls = tostring(o):match("%.([%w]+)@") or "?"
        local fl = sp and tostring(sp:getProperties():getFlagsList()) or ""
        if i == 0 then parts[#parts + 1] = "floor" .. fl else parts[#parts + 1] = cls .. ":" .. (sp and sp:getName() or "?") end
    end
    return table.concat(parts, ";")
end

-- change the state of an object that is already in the world (a map window or door) and say how to put it back
function Nav.modify(m, added)
    local s = sq(m.x, m.y, m.z or 0)
    local objs = s:getObjects()
    local who = getOnlinePlayers():get(0)
    for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local cls = tostring(o):match("%.([%w]+)@")
        if cls == m.cls and o:getNorth() == m.north then
            if cls == "IsoWindow" then
                local was = { open = o:IsOpen(), locked = o:isLocked(), smashed = o:isSmashed() }
                if m.op == "open" then if not o:IsOpen() then o:setIsLocked(false) o:ToggleWindow(who) end
                elseif m.op == "close" then if o:IsOpen() then o:ToggleWindow(who) end
                elseif m.op == "smash" then o:setSmashed(true)
                elseif m.op == "lock" then o:setIsLocked(true)
                elseif m.op == "unlock" then o:setIsLocked(false) end
                added[#added + 1] = { s, nil, function()
                    if o:IsOpen() ~= was.open then o:ToggleWindow(who) end
                    o:setIsLocked(was.locked)
                    Nav.refresh(s)
                end }
            else
                local was = { open = o:IsOpen(), locked = o:isLocked() }
                if m.op == "open" then o:setLocked(false) if not o:IsOpen() then o:ToggleDoorSilent() end
                elseif m.op == "close" then if o:IsOpen() then o:ToggleDoorSilent() end
                elseif m.op == "lock" then o:setLocked(true)
                elseif m.op == "unlock" then o:setLocked(false) end
                added[#added + 1] = { s, nil, function()
                    if o:IsOpen() ~= was.open then o:ToggleDoorSilent() end
                    o:setLocked(was.locked)
                    Nav.refresh(s)
                end }
            end
            Nav.refresh(s)
            return true
        end
    end
    error("no such object to modify")
end

function Nav.run(spec, emit)
    if spec.quiet ~= nil then Nav.quiet = spec.quiet end
    local N = spec.size or 14
    local ox, oy
    if spec.origin then ox, oy = spec.origin[1], spec.origin[2] else ox, oy = Nav.findBlock(N, 0, spec.phase, spec.height) end
    if not ox then emit('{"kind":"noarena"}') emit('{"kind":"fin"}') return end
    emit(string.format('{"kind":"arena","ox":%d,"oy":%d,"size":%d}', ox, oy, N))
    local st = { emit = emit, ox = ox, oy = oy, ci = 0 }
    local added = {}
    local handler
    local function nextCase()
        for _, a in ipairs(added) do
            if a[3] then pcall(a[3]) else pcall(function() a[1]:transmitRemoveItemFromSquare(a[2]) Nav.refresh(a[1]) end) end
        end
        -- whatever is left on a touched square besides its floor is removed, and reported
        for _, s in ipairs(added.squares or {}) do
            local objs = s:getObjects()
            local keep = added.orig and added.orig[s] or {}
            local extra = {}
            for i = 0, objs:size() - 1 do if not keep[objs:get(i)] then extra[#extra + 1] = objs:get(i) end end
            if #extra > 0 then
                st.dirty = (st.dirty or 0) + 1
                for _, o in ipairs(extra) do pcall(function() o:removeFromSquare() end) end
                Nav.refresh(s)
                emit(string.format('{"kind":"dirty","after":"%s","left":%d}', st.case and st.case.id or "?", #extra))
            end
        end
        added = { squares = {}, orig = {} }
        st.ci = st.ci + 1
        st.case = spec.cases[st.ci]
        if not st.case then
            for x = ox - 1, ox + N do for y = oy - 1, oy + N do local q = sq(x, y, 0) if q then Nav.refresh(q) end end end
            Events.OnTick.Remove(handler)
            emit('{"kind":"fin"}')
            return false
        end
        st.qi = 0
        st.settle = st.case.settle or 0
        local ok, err = pcall(function()
            for _, t in ipairs(st.case.things or {}) do Nav.add(st.case, ox, oy, t, added) end
            for _, m in ipairs(st.case.mods or {}) do Nav.modify(m, added) end
        end)
        if ok and spec.describe and st.case.things and st.case.things[1] then
            local t1 = st.case.things[1]
            local ds = sq(ox + t1.x, oy + t1.y, t1.z or 0)
            if ds then emit(string.format('{"kind":"built","id":"%s","sq":"%s"}', st.case.id, Nav.describe(ds))) end
        end
        -- the pose of every vehicle that was just placed (centre, yaw, forward vector, extents), so the hull can be fitted to the route's corner points
        for _, v in ipairs(added.vehicles or {}) do
            pcall(function()
                local sc = v:getScript()
                local e, com = sc:getExtents(), sc:getCenterOfMassOffset()
                local fw = v:getForwardVector(Vector3f.new())
                emit(string.format('{"kind":"vehicle","id":"%s","script":"%s","x":%.4f,"y":%.4f,"ay":%.4f,"fx":%.5f,"fz":%.5f,"ext":[%.4f,%.4f,%.4f],"com":[%.4f,%.4f,%.4f]}',
                    st.case.id, tostring(sc:getName()), v:getX() - ox, v:getY() - oy, v:getAngleY(), fw:x(), fw:z(), e:x(), e:y(), e:z(), com:x(), com:y(), com:z()))
            end)
        end
        if not ok then emit(string.format('{"kind":"builderror","id":"%s","text":"%s"}', st.case.id, tostring(err):gsub('"', "'"))) st.case.queries = {} end
        return true
    end
    nextCase()
    handler = function()
        if not st.case then return end
        if st.settle and st.settle > 0 then st.settle = st.settle - 1 return end
        if not st.actor then
            st.qi = st.qi + 1
            local q = st.case.queries[st.qi]
            if not q then
                if not nextCase() then return end
                return
            end
            st.q = q
            local qz, qtz = q.z or q[6] or 0, q.tz or q[7] or q.z or q[6] or 0
            st.actor = newActor(q[5] or "zombie", ox + q[1], oy + q[2], qz)
            if st.actor and qz > 0 then pcall(function() st.actor:setZ(qz) end) end
            if not st.actor then emit('{"kind":"noactor"}') Events.OnTick.Remove(handler) emit('{"kind":"fin"}') return end
            st.pf = st.actor:getPathFindBehavior2()
            st.pf:reset()
            st.pf:pathToLocation(ox + q[3], oy + q[4], qtz)
            st.ticks = 0
            return
        end
        st.ticks = st.ticks + 1
        local ok, r = pcall(function() return st.pf:update() end)
        local name = ok and tostring(r) or ("err " .. tostring(r))
        if name ~= "Working" then finishQuery(st, name, st.ticks) return end
        local has = false
        pcall(function() has = st.actor:getPath2() ~= nil end)
        if has and st.ticks > 2 then finishQuery(st, "HasPath", st.ticks) return end
        if st.ticks > (st.case.ticks or 150) then finishQuery(st, "Timeout", st.ticks) end
    end
    Events.OnTick.Add(handler)
end


-- several arena runs one after another in one block (each spec has its own origin); the lines of all of them are emitted, then one fin
function Nav.runMany(specs, emit)
    local i = 0
    local function nxt()
        i = i + 1
        if i > #specs then emit('{"kind":"fin"}') return end
        Nav.run(specs[i], function(line)
            if line:find('"kind":"fin"', 1, true) then nxt() else emit(line) end
        end)
    end
    nxt()
end
