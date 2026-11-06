-- Shared part of the zombie-follows-a-route client trials (zfollow.lua, zfollow_repath.lua): the arena finder, the pieces and the trial runner. Zombies are put in small built arenas and made to notice the standing player; their
-- position, state and flags are recorded at every update by the client mod. Arena pieces come from navlib.lua (the same builder the server probes use; it lives in
-- tests/oracle/zombies and is copied next to this script by `tools/oracle/client_motion.py --extra-lua tests/oracle/zombies/navlib.lua`).
-- the builder looks for "the player" the way the server mod does: a stand-in is installed only while it builds and then taken away, so the game's own Lua keeps its function
local realGetOnlinePlayers = getOnlinePlayers
local function withStandIn(fn, ...)
    getOnlinePlayers = function() return { get = function(_, i) return getPlayer() end } end
    local ok, a, b = pcall(fn, ...)
    getOnlinePlayers = realGetOnlinePlayers
    if not ok then error(a) end
    return a, b
end
Pz.dofile("navlib.lua")
local M = Pz.lib("lib.lua")
local p = Pz.player()
M.quiet(false)
M.holdHour(12)
Pz.set("ZombieLore.Speed", 3)
local C = M.CENTRE
Pz.tpHold(C.x, C.y, 0, 90, 8)
Pz.wait(60)
local ox, oy = withStandIn(Nav.findBlock, 14, 0)
Pz.log({ ev = "arena", ox = ox, oy = oy })
if not ox then Pz.done() return end

local function cleanup(added)
    for _, a in ipairs(added) do
        if a[3] then pcall(a[3]) else pcall(function() a[1]:transmitRemoveItemFromSquare(a[2]) Nav.refresh(a[1]) end) end
    end
    for _, s in ipairs(added.squares or {}) do
        local keep = added.orig and added.orig[s] or {}
        local objs = s:getObjects()
        local extra = {}
        for i = 0, objs:size() - 1 do if not keep[objs:get(i)] then extra[#extra + 1] = objs:get(i) end end
        for _, o in ipairs(extra) do pcall(function() o:removeFromSquare() end) end
        Nav.refresh(s)
    end
end

-- the walls of a one square wide corridor along `path` (squares in order)
local function corridor(path)
    local index, walls, seen = {}, {}, {}
    for i, c in ipairs(path) do index[c[1] .. "," .. c[2]] = i end
    for _, c in ipairs(path) do
        for _, d in ipairs({ { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } }) do
            local nb = { c[1] + d[1], c[2] + d[2] }
            local ni, ci = index[nb[1] .. "," .. nb[2]], index[c[1] .. "," .. c[2]]
            if not (ni and math.abs(ni - ci) == 1) then
                local w
                if d[2] == 0 then w = { math.max(c[1], nb[1]), c[2], "W" } else w = { c[1], math.max(c[2], nb[2]), "N" } end
                local key = w[1] .. "," .. w[2] .. w[3]
                if not seen[key] then seen[key] = true walls[#walls + 1] = { kind = "mapwall", x = w[1], y = w[2], dir = w[3] } end
            end
        end
    end
    return walls
end

local function line(kind, x, y0, y1, extra)
    local out = {}
    for y = y0, y1 do
        local t = { kind = kind, x = x, y = y, dir = "W" }
        if extra then for k, v in pairs(extra) do t[k] = v end end
        out[#out + 1] = t
    end
    return out
end

local function ring(kind, x0, y0, w, h, extra)
    local out = {}
    local function add(x, y, d) local t = { kind = kind, x = x, y = y, dir = d } if extra then for k, v in pairs(extra) do t[k] = v end end out[#out + 1] = t end
    for x = x0, x0 + w - 1 do add(x, y0, "N") add(x, y0 + h, "N") end
    for y = y0, y0 + h - 1 do add(x0, y, "W") add(x0 + w, y, "W") end
    return out
end

local function dist(a, b) return math.sqrt((a:getX() - b:getX()) ^ 2 + (a:getY() - b:getY()) ^ 2) end

-- one trial. spec: tag, things, player {x,y}, zombie {x,y}, seconds, stop (function(z) -> bool), watch (function(z) -> table|nil, called every 15 updates), speed (zombie speed option), crawler
local function trial(spec)
    local added = { squares = {}, orig = {} }
    for _, t in ipairs(spec.things or {}) do
        local ok, err = pcall(withStandIn, Nav.add, nil, ox, oy, t, added)
        if not ok then Pz.log({ ev = "build_error", tag = spec.tag, err = tostring(err) }) end
    end
    for _, a in ipairs(added) do end
    Pz.wait(45)
    local px, py = ox + spec.player[1] + 0.5, oy + spec.player[2] + 0.5
    Pz.tpHold(px, py, 0, 30, 3)
    Pz.wait(30)
    if spec.speed then Pz.set("ZombieLore.Speed", spec.speed) end
    if spec.cognition then Pz.set("ZombieLore.Cognition", spec.cognition) end
    local function option(name) local ok, v = pcall(function() return getSandboxOptions():getOptionByName(name):getValue() end) return ok and v or "unreadable" end
    Pz.log({ ev = "options", tag = spec.tag, speed = option("ZombieLore.Speed"), cognition = option("ZombieLore.Cognition") })
    local z = M.zombie(ox + spec.zombie[1] + 0.5, oy + spec.zombie[2] + 0.5, px, py, spec.crawler)
    if not z then Pz.log({ ev = "no_zombie", tag = spec.tag }) cleanup(added) return end
    local all = { z }
    for _, e in ipairs(spec.extra or {}) do          -- more zombies of the same trial (spec.extra = { {x, y}, ... }), all made to notice the player; all are tracked
        local z2 = M.zombie(ox + e[1] + 0.5, oy + e[2] + 0.5, px, py, spec.crawler)
        if z2 then all[#all + 1] = z2 end
    end
    Pz.track(all)
    Pz.rec(spec.tag)
    Pz.log({ ev = "trial_start", tag = spec.tag, zx = z:getX(), zy = z:getY(), px = px, py = py })
    Pz.wait(20)
    for _, zz in ipairs(all) do Pz.call(zz, "spotted", p, true) end
    local n0 = Pz.n()
    local arrived
    while Pz.n() - n0 < (spec.seconds or 60) * 60 do
        Pz.wait(1)
        local k = Pz.n() - n0
        if k % 90 == 0 then for _, zz in ipairs(all) do if not Pz.call(zz, "getTarget") then Pz.call(zz, "spotted", p, true) end end end
        if spec.mover then spec.mover(k, p, ox, oy) end
        if spec.watch and k % (spec.every or 15) == 0 then
            local w = spec.watch(z, all)
            if w then w.ev = "watch" w.tag = spec.tag w.k = k Pz.log(w) end
        end
        local passed = (not spec.noarrive) and (spec.barrier and (z:getX() > ox + 7.2) or (not spec.barrier and dist(z, p) < 4))
        if passed and not arrived then arrived = k end
        if arrived and k - arrived > (spec.after or 0) then break end
        if Pz.call(p, "isDead") then Pz.log({ ev = "player_dead", tag = spec.tag }) break end
        if spec.stop and spec.stop(z) then break end
        if Pz.call(z, "isDead") then break end
    end
    if spec.cognition then Pz.set("ZombieLore.Cognition", 3) end
    if spec.speed then Pz.set("ZombieLore.Speed", 3) end
    Pz.log({ ev = "trial_end", tag = spec.tag, k = Pz.n() - n0, arrived = arrived, zx = z:getX(), zy = z:getY(), dist = dist(z, p) })
    Pz.rec(nil)
    Pz.track({})
    for _, zz in ipairs(all) do M.removeZombie(zz) end
    cleanup(added)
    Pz.wait(60)
end

local function pfTarget(z)
    local pf = Pz.call(z, "getPathFindBehavior2")
    if not pf then return nil end
    return { tx = Pz.call(pf, "getTargetX"), ty = Pz.call(pf, "getTargetY"), plen = Pz.call(pf, "getPathLength"), pathing = Pz.call(z, "isPathing"), zx = z:getX(), zy = z:getY(), px = p:getX(), py = p:getY() }
end
local function pathId(z) local pa = Pz.call(z, "getPath2") return pa and tostring(pa) or "none" end
local function doorWall(open, locked) local t = line("mapwall", 6, 0, 13) t[6] = { kind = "doorfull", x = 6, y = 5, dir = "W", open = open, locked = locked } return t end
local function doorWatch(z)
    local sq = getCell():getGridSquare(ox + 6, oy + 5, 0)
    local objs = sq:getObjects()
    for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        if tostring(o):find("IsoDoor") then return { door_health = Pz.call(o, "getHealth"), door_open = Pz.call(o, "IsOpen"), door_locked = Pz.call(o, "isLocked"), thump = Pz.call(z, "getThumpTarget") ~= nil, zx = z:getX() } end
    end
    return { door_gone = true, zx = z:getX() }
end

return { trial = trial, line = line, ring = ring, corridor = corridor, pfTarget = pfTarget, pathId = pathId, doorWall = doorWall, doorWatch = doorWatch,
    ox = ox, oy = oy, dist = dist, M = M }
