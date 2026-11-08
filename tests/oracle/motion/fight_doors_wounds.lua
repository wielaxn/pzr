-- Fight measurements, second script (stock client, solo world; harness author): the thump rate on a door and on a window by zombie kind (item 5), and the wound
-- a zombie attack leaves, read back part by part (item 6). Builds on tests/oracle/doors_containers/client/zdoor.lua (the one-square cell with three very tough walls
-- and a door or window on the west edge; the player stands in the cell; one zombie made aware of the player starts 4.5 squares west on the row).
-- Part 1 tags thump_<kind>_<door|window>_r<n>: every update one row; the sounds of the thumps are in the "snd" lines under the tag (radius 20, volume 20).
-- Part 2 tags wound_r<n>: the player is NOT invulnerable here; the zombie attacks it for a few seconds; every change of a part's wound state is logged with the
-- whole readback of that part (kind flags, times, bleeding, infected flags), and the body's infection state; a second readback of the first wound comes 5 s later.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label fight_doors_wounds --script tests/oracle/motion/fight_doors_wounds.lua --seconds 1500
local SMOKE = false
local function N(full, smoke) if SMOKE then return smoke end return full end

local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
local cell = getCell()
local CX, CY = math.floor(C.x), math.floor(C.y)
Pz.call(p, "setGodMod", true)
Pz.tpHold(C.x, C.y, 0, 60)
Pz.wait(90)
local SQ = function(x, y) return cell:getGridSquare(x, y, 0) end

----------------------------------------------------------------------- the cell
local base = {}
for dx = -2, 2 do for dy = -2, 2 do local s = SQ(CX + dx, CY + dy) base[dx .. "," .. dy] = s and s:getObjects():size() or 0 end end
local function cleanup()
    for dx = -2, 2 do for dy = -2, 2 do
        local s = SQ(CX + dx, CY + dy)
        if s then
            local objs = s:getObjects()
            for i = objs:size() - 1, base[dx .. "," .. dy], -1 do Pz.call(s, "transmitRemoveItemFromSquare", objs:get(i)) end
            Pz.call(s, "RecalcAllWithNeighbours", true)
        end
    end end
end
local function wall(x, y, north)
    local s = SQ(x, y)
    local w = IsoThumpable.new(cell, s, north and "walls_exterior_wooden_01_25" or "walls_exterior_wooden_01_24", north, {})
    w:setCanBarricade(false) w:setMaxHealth(100000) w:setHealth(100000) w:setIsThumpable(true)
    s:AddSpecialObject(w) s:RecalcAllWithNeighbours(true)
end
local function buildCell()
    wall(CX, CY, true)
    wall(CX, CY + 1, true)
    wall(CX + 1, CY, false)
end

----------------------------------------------------------------------- part 1: thump rate by zombie kind
local KINDS = { { "sprinter", 1, false }, { "fastshambler", 2, false }, { "shambler", 3, false }, { "crawler", 3, true } }
local function thumpTrial(kind, speedOption, crawler, object, rep, maxUpdates)
    cleanup()
    Pz.wait(10)
    buildCell()
    local s = SQ(CX, CY)
    local obj
    if object == "door" then
        obj = IsoDoor.new(cell, s, getSprite("fixtures_doors_01_0"), false)
        s:AddSpecialObject(obj)
        obj:setLocked(false) obj:setLockedByKey(false)
        if not obj:IsOpen() then Pz.call(obj, "ToggleDoorSilent") end
    else
        obj = IsoWindow.new(cell, s, getSprite("fixtures_windows_01_0"), false)
        s:AddSpecialObject(obj)
        obj:setIsLocked(false)
    end
    s:RecalcAllWithNeighbours(true)
    Pz.wait(20)
    local tag = "thump_" .. kind .. "_" .. object .. "_r" .. rep
    Pz.set("ZombieLore.Speed", speedOption)
    local z = Pz.addZombie(CX - 4.5, CY + 0.5, 0, "Generic01", crawler)
    if not z then Pz.log({ ev = "nozombie", tag = tag }) return end
    Pz.call(z, "setForwardDirection", Vector2.new(1, 0))
    Pz.call(z, "spotted", p, true)
    Pz.track({ z })
    Pz.rec(tag)
    local n0, closed, kicks = Pz.n(), (object == "window"), 0
    for t = 1, maxUpdates do
        Pz.wait(1)
        local zx = z:getX() - CX
        if not closed and zx > -2.4 then
            closed = true
            Pz.call(obj, "ToggleDoorSilent")
            s:RecalcAllWithNeighbours(true)
            Pz.log({ ev = "door_shut", tag = tag, t = Pz.n() - n0, zx = zx })
        end
        if t % 20 == 0 and Pz.call(z, "getCurrentStateName") == "ZombieIdleState" and zx < -0.9 then
            -- the zombie that stops idle at the wall is sent again, as in the earlier door trials (a noise at the cell and a new route request)
            pcall(function() addSound(nil, CX + 0.5, CY + 0.5, 0, 40, 100) end)
            Pz.call(z, "pathToLocation", CX + 0.5, CY + 0.5, 0)
            kicks = kicks + 1
        end
        if t % 60 == 0 then
            Pz.log({ ev = "thump_watch", tag = tag, t = Pz.n() - n0, zx = zx, state = Pz.call(z, "getCurrentStateName"), hp = Pz.call(obj, "getHealth"),
                     thumping = Pz.call(z, "getThumpTarget") ~= nil, present = (object == "window") and not Pz.call(obj, "isSmashed") or true })
        end
        if Pz.call(p, "isDead") then break end
        if object == "window" and Pz.call(obj, "isSmashed") then Pz.log({ ev = "window_smashed", tag = tag, t = Pz.n() - n0 }) break end
    end
    Pz.log({ ev = "thump_end", tag = tag, kicks = kicks, updates = Pz.n() - n0, hp = Pz.call(obj, "getHealth") })
    Pz.rec(nil)
    Pz.track({})
    M.removeZombie(z)
    Pz.wait(30)
end
for rep = 1, N(1, 1) do
    for _, k in ipairs(KINDS) do
        if not SMOKE or k[1] == "shambler" then
            thumpTrial(k[1], k[2], k[3], "door", rep, N(1500, 700))
            thumpTrial(k[1], k[2], k[3], "window", rep, N(1500, 700))
        end
    end
end
cleanup()
Pz.wait(30)

----------------------------------------------------------------------- part 2: wounds of a zombie attack
local function partList()
    local bd = p:getBodyDamage()
    local parts = Pz.call(bd, "getBodyParts")
    local out = {}
    if parts then for i = 0, parts:size() - 1 do out[#out + 1] = parts:get(i) end end
    return out
end
local function partName(bp) return tostring(Pz.call(bp, "getType")) end
local function readPart(bp)
    return { part = partName(bp), bitten = Pz.call(bp, "bitten"), scratched = Pz.call(bp, "scratched"), cut = Pz.call(bp, "isCut"), deep = Pz.call(bp, "isDeepWounded"),
             bleeding = Pz.call(bp, "bleeding"), bleed_time = Pz.call(bp, "getBleedingTime"), bite_time = Pz.call(bp, "getBiteTime"), scratch_time = Pz.call(bp, "getScratchTime"),
             cut_time = Pz.call(bp, "getCutTime"), deep_time = Pz.call(bp, "getDeepWoundTime"), health = Pz.call(bp, "getHealth"), pain = Pz.call(bp, "getPain"),
             add_pain = Pz.call(bp, "getAdditionalPain"), infected_wound = Pz.call(bp, "isInfectedWound"), wound_infection = Pz.call(bp, "getWoundInfectionLevel"),
             bandaged = Pz.call(bp, "bandaged"), fracture_time = Pz.call(bp, "getFractureTime"), bleed_stem = Pz.call(bp, "IsBleedingStemmed") }
end
local function signature(bp)
    local r = readPart(bp)
    return table.concat({ tostring(r.bitten), tostring(r.scratched), tostring(r.cut), tostring(r.deep), string.format("%.1f", r.bite_time or 0), string.format("%.1f", r.scratch_time or 0),
                          string.format("%.1f", r.cut_time or 0), string.format("%.1f", r.deep_time or 0) }, "|")
end
local function bodyRead()
    local bd = p:getBodyDamage()
    return { infected = Pz.call(bd, "IsInfected"), infection_time = Pz.call(bd, "getInfectionTime"), fake = Pz.call(bd, "IsFakeInfected"), parts_bitten = Pz.call(bd, "getNumPartsBitten"),
             wounded = Pz.call(bd, "IsWounded"), health = Pz.call(bd, "getHealth"), infection_level = Pz.call(bd, "getInfectionLevel") }
end
local function restoreBody()
    local bd = p:getBodyDamage()
    Pz.call(bd, "RestoreToFullHealth")
    Pz.call(p, "setHealth", 1.0)
end

local function woundTrial(rep, speedOption)
    Pz.noGod = true
    Pz.call(p, "setGodMod", false)
    restoreBody()
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(30)
    Pz.set("ZombieLore.Speed", speedOption)
    local tag = "wound_r" .. rep
    local z = M.zombie(C.x + 2.5, C.y, C.x, C.y, false)
    if not z then Pz.log({ ev = "nozombie", tag = tag }) return end
    Pz.track({ z })
    Pz.call(z, "spotted", p, true)
    Pz.rec(tag)
    local sig, first, n0 = {}, nil, Pz.n()
    for _, bp in ipairs(partList()) do sig[partName(bp)] = signature(bp) end
    local events, secondChecked = 0, false
    while Pz.n() - n0 < N(720, 480) and not Pz.call(p, "isDead") do
        Pz.wait(1)
        for _, bp in ipairs(partList()) do
            local name = partName(bp)
            local now = signature(bp)
            if now ~= sig[name] then
                sig[name] = now
                events = events + 1
                local r = readPart(bp)
                r.ev = "wound_change" r.tag = tag r.t = Pz.n() - n0 r.zstate = Pz.call(z, "getCurrentStateName") r.zdist = M.dist(p, z:getX(), z:getY())
                r.body = bodyRead() r.n_change = events
                Pz.log(r)
                if not first then first = { bp = bp, at = Pz.n() } end
            end
        end
        if first and Pz.n() - first.at == 300 and not secondChecked then
            secondChecked = true
            local r = readPart(first.bp)
            r.ev = "wound_later" r.tag = tag r.t = Pz.n() - n0 r.body = bodyRead()
            Pz.log(r)
        end
        if events >= 6 then break end
    end
    Pz.log({ ev = "wound_end", tag = tag, changes = events, updates = Pz.n() - n0, dead = Pz.call(p, "isDead") })
    Pz.rec(nil)
    Pz.track({})
    M.removeZombie(z)
    Pz.wait(30)
    Pz.noGod = false
    Pz.call(p, "setGodMod", true)
    local k = 0
    while not M.upright() and k < 900 do Pz.wait(1) k = k + 1 end
    if k > 0 then Pz.log({ ev = "upright_wait", tag = tag, updates = k }) end
    restoreBody()
end
for rep = 1, N(10, 1) do
    woundTrial(rep, (rep % 2 == 0) and 3 or 2)
end

if not Pz.suite then Pz.done() end
