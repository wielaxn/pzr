-- ZC-RUN-1 (stock client, solo world; harness author; queue "Zombie, animal and vehicle catalogue runs", spec sim/zombie-catalogue.md ZC1 to ZC5):
-- the first attack of a zombie against a standing player under set conditions, counted per trial:
--   ctrl_<kind>   open field, one zombie of a kind (sh shambler, sp sprinter, cr crawler) from 3 squares, made aware of the player        -> contact distance, wound, slow factor
--   wall_<kind>   the player in a one-square cell (walls north, south and east) with the west edge closed by a very tough wall; the zombie comes from the west
--   door_<kind>   the same with a closed door on the west edge (the door is open until the zombie is 2.4 squares away, as in zdoor.lua)
--   open_<kind>   the same cell with the west edge open (the control of wall and door: same place, same distances)
--   nopen_, nwall_, ndoor_  the same three, but the zombie starts 0.55 squares from the player on the other side of the edge (inside the 0.72 reach): is the edge what stops the bite?
--   prone_<kind>  the player held knocked down on the floor (state PlayerKnockedDown set every update), zombie from 3 squares
--   ghost_<kind>  the player in ghost mode, zombie from 3 squares
--   shove_<side>  the player faces east and spams the shove key (Space); one zombie starts 3 squares away on the front, left, right or back side
-- Per update (every trial): the player and the zombie row (Pz.rec). Events: trial_start, aux (a change of wound count, slow factor and timer, shove flag), trial_end.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label zc_run1 --script tests/oracle/motion/zc_run1.lua --seconds 3500
-- Report: python3 tests/oracle/motion/zc_run1_report.py .local/motion/<run>/mod_output.jsonl
local SMOKE = false
local function N(full, smoke) if SMOKE then return smoke end return full end

local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
local cell = getCell()
local CX, CY = math.floor(C.x), math.floor(C.y)
Pz.set("ZombieLore.Sight", 2)
Pz.set("ZombieLore.Hearing", 2)
Pz.call(p, "setGodMod", true)         -- the invulnerable player still gets wounds (read back); with a vulnerable player the zombies of later trials found no path to it (measured)
local SQ = function(x, y) return cell:getGridSquare(x, y, 0) end
Pz.tpHold(C.x, C.y, 0, 60)            -- the squares of the cell must be loaded before their object counts are taken
Pz.wait(90)

local AFTER_ATTACK = 150          -- updates kept after the first attack starts
local IDLE_GIVE_UP = 300          -- updates of idling before a trial is counted as "no attack"
local MAX_UPDATES = 1500

----------------------------------------------------------------------- the cell (as in fight_doors_wounds.lua)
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
local function buildCell(west)
    wall(CX, CY, true)
    wall(CX, CY + 1, true)
    wall(CX + 1, CY, false)
    local s = SQ(CX, CY)
    local obj
    if west == "wall" then
        wall(CX, CY, false)
    elseif west == "door" then
        obj = IsoDoor.new(cell, s, getSprite("fixtures_doors_01_0"), false)
        s:AddSpecialObject(obj)
        obj:setLocked(false) obj:setLockedByKey(false)
        if not obj:IsOpen() then Pz.call(obj, "ToggleDoorSilent") end
    end
    s:RecalcAllWithNeighbours(true)
    return obj
end

----------------------------------------------------------------------- body state
local function partList()
    local out = {}
    local parts = Pz.call(p:getBodyDamage(), "getBodyParts")
    if parts then for i = 0, parts:size() - 1 do out[#out + 1] = parts:get(i) end end
    return out
end
local function woundCount()
    local n = 0
    for _, bp in ipairs(partList()) do
        if Pz.call(bp, "bitten") or Pz.call(bp, "scratched") or Pz.call(bp, "isCut") or Pz.call(bp, "isDeepWounded") then n = n + 1 end
    end
    return n
end
local function woundKinds()
    local t = {}
    for _, bp in ipairs(partList()) do
        local k = (Pz.call(bp, "bitten") and "B" or "") .. (Pz.call(bp, "scratched") and "S" or "") .. (Pz.call(bp, "isCut") and "C" or "") .. (Pz.call(bp, "isDeepWounded") and "D" or "")
        if k ~= "" then t[#t + 1] = tostring(Pz.call(bp, "getType")) .. ":" .. k end
    end
    return table.concat(t, ",")
end
local function restoreBody()
    Pz.call(p:getBodyDamage(), "RestoreToFullHealth")
    Pz.call(p, "setHealth", 1.0)
    local st = p:getStats()
    Pz.call(st, "set", CharacterStat.PANIC, 0)
end
local function waitUpright(tag)
    local k = 0
    while not M.upright() and k < 900 do Pz.wait(1) k = k + 1 end
    if k > 0 then Pz.log({ ev = "upright_wait", tag = tag, updates = k }) end
end

----------------------------------------------------------------------- one trial
-- spec: tag, option (zombie speed 1..3), crawler, zx, zy (start of the zombie), px, py (the player's place), face (player's forward dx, dy), west (cell edge), prone, ghost, shove, max
local function trial(spec)
    cleanup()
    Pz.wait(10)
    local door = nil
    if spec.west then door = buildCell(spec.west) end
    restoreBody()
    Pz.set("ZombieLore.Speed", spec.option)
    Pz.call(p, "setGhostMode", spec.ghost and true or false)
    Pz.tpHold(spec.px, spec.py, 0, 45)
    Pz.wait(30)
    local f = spec.face or { 1, 0 }
    Pz.call(p, "setForwardDirection", Vector2.new(f[1], f[2]))
    if spec.shove then Pz.mouse(1100, 360) Pz.wait(20) end
    local z = M.zombie(spec.zx, spec.zy, spec.px, spec.py, spec.crawler)
    if not z then Pz.log({ ev = "nozombie", tag = spec.tag }) return true end
    Pz.track({ z })
    Pz.call(z, "spotted", p, true)
    Pz.rec(spec.tag)
    Pz.log({ ev = "trial_start", tag = spec.tag, option = spec.option, crawler = spec.crawler or false, zx = spec.zx, zy = spec.zy, px = p:getX(), py = p:getY(),
             west = spec.west, prone = spec.prone or false, ghost = spec.ghost or false, ghost_read = Pz.call(p, "isGhostMode"), near = spec.near or false, shove = spec.shove or false, fx = f[1], fy = f[2],
             wounds0 = woundCount(), slow = Pz.call(p, "getSlowFactor") })
    local n0, firstAttack, idle, kicks = Pz.n(), nil, 0, 0
    local lastWounds, lastSlow, lastTimer, lastShove = woundCount(), Pz.call(p, "getSlowFactor"), Pz.call(p, "getSlowTimer"), false
    local doorShut = (spec.west ~= "door")
    local shoveHeld, shoveClock = false, 0
    local wounds, attackUpdates, attackEpisodes, wasAttacking = 0, 0, 0, false
    for t = 1, spec.max or MAX_UPDATES do
        if spec.prone then
            Pz.call(p, "setKnockedDown", true)
            Pz.call(p, "setOnFloor", true)
        end
        if spec.shove then
            shoveClock = shoveClock + 1
            if shoveClock % 40 == 1 and not shoveHeld then Pz.key("space", true) shoveHeld = true
            elseif shoveClock % 40 == 4 and shoveHeld then Pz.key("space", false) shoveHeld = false end
        end
        Pz.wait(1)
        local st = Pz.call(z, "getCurrentStateName") or ""
        local attacking = st:find("Attack") ~= nil
        if attacking then
            attackUpdates = attackUpdates + 1
            if not wasAttacking then attackEpisodes = attackEpisodes + 1 end
            if not firstAttack then firstAttack = Pz.n() end
        end
        wasAttacking = attacking
        if door and not doorShut then
            local zx = z:getX() - CX
            if zx > -2.4 then
                doorShut = true
                Pz.call(door, "ToggleDoorSilent")
                SQ(CX, CY):RecalcAllWithNeighbours(true)
                Pz.log({ ev = "door_shut", tag = spec.tag, t = Pz.n() - n0, zx = zx })
            end
        end
        if spec.west and t % 20 == 0 and st == "ZombieIdleState" and (z:getX() - CX) < -0.9 then
            pcall(function() addSound(nil, CX + 0.5, CY + 0.5, 0, 40, 100) end)
            Pz.call(z, "pathToLocation", CX + 0.5, CY + 0.5, 0)
            kicks = kicks + 1
        end
        local w, sf, stm = woundCount(), Pz.call(p, "getSlowFactor"), Pz.call(p, "getSlowTimer")
        local sh = Pz.call(p, "isDoShove") and true or false
        if w ~= lastWounds or sf ~= lastSlow or stm ~= lastTimer or sh ~= lastShove then
            Pz.log({ ev = "aux", tag = spec.tag, t = Pz.n() - n0, wounds = w, slow = sf, timer = stm, shoving = sh, zstate = st, zd = M.dist(p, z:getX(), z:getY()) })
            if w > lastWounds then wounds = wounds + (w - lastWounds) Pz.log({ ev = "wound", tag = spec.tag, t = Pz.n() - n0, kinds = woundKinds(), shoving = sh, zstate = st }) end
            lastWounds, lastSlow, lastTimer, lastShove = w, sf, stm, sh
        end
        idle = (st == "ZombieIdleState") and idle + 1 or 0
        if spec.shove then
            if Pz.n() - n0 > (spec.max or MAX_UPDATES) - 1 then break end
        else
            if firstAttack and Pz.n() - firstAttack > AFTER_ATTACK then break end
            if idle > IDLE_GIVE_UP and not spec.west then break end
        end
        if Pz.call(z, "isDead") or Pz.call(p, "isDead") then break end
    end
    if shoveHeld then Pz.key("space", false) end
    Pz.log({ ev = "trial_end", tag = spec.tag, updates = Pz.n() - n0, attacked = firstAttack ~= nil, first_attack_t = firstAttack and (firstAttack - n0), wounds = wounds,
             wounded_parts = woundKinds(), attack_updates = attackUpdates, episodes = attackEpisodes, kicks = kicks, zstate = Pz.call(z, "getCurrentStateName"),
             zdist = M.dist(p, z:getX(), z:getY()), upright = M.upright() })
    Pz.rec(nil)
    Pz.track({})
    M.removeZombie(z)
    Pz.call(p, "setGhostMode", false)
    Pz.wait(20)
    cleanup()
    restoreBody()
    waitUpright(spec.tag)
    return M.upright()
end

local function field(tag, option, crawler, ang, extra)
    local spec = { tag = tag, option = option, crawler = crawler, px = C.x, py = C.y, zx = C.x + 3 * math.cos(ang), zy = C.y + 3 * math.sin(ang) }
    for k, v in pairs(extra or {}) do spec[k] = v end
    return trial(spec)
end
local function inCell(tag, option, crawler, west, extra)
    local spec = { tag = tag, option = option, crawler = crawler, west = west, px = CX + 0.25, py = CY + 0.5, zx = CX - 4.5, zy = CY + 0.5, max = 900 }
    for k, v in pairs(extra or {}) do spec[k] = v end
    return trial(spec)
end

local function nearCell(tag, option, crawler, west)
    return trial({ tag = tag, option = option, crawler = crawler, west = west, near = true, px = CX + 0.25, py = CY + 0.5, zx = CX - 0.3, zy = CY + 0.5, max = 300 })
end
local KINDS = { sh = { 3, false }, sp = { 1, false }, cr = { 3, true } }
local alive = true
local function run(tag, fn) if alive then alive = fn() end end

for rep = 1, N(8, 1) do
    local ang = (rep - 1) * math.pi / 4 + 0.3
    for _, k in ipairs({ "sh", "sp", "cr" }) do
        run("ctrl_" .. k .. "_r" .. rep, function() return field("ctrl_" .. k .. "_r" .. rep, KINDS[k][1], KINDS[k][2], ang) end)
    end
end
for rep = 1, N(4, 1) do
    for _, k in ipairs({ "sh", "sp" }) do
        run("open", function() return inCell("open_" .. k .. "_r" .. rep, KINDS[k][1], KINDS[k][2], nil) end)
        run("wall", function() return inCell("wall_" .. k .. "_r" .. rep, KINDS[k][1], KINDS[k][2], "wall") end)
        run("door", function() return inCell("door_" .. k .. "_r" .. rep, KINDS[k][1], KINDS[k][2], "door") end)
    end
end
for rep = 1, N(10, 1) do
    for _, k in ipairs({ "sh", "sp" }) do
        if k == "sh" or rep <= N(6, 1) then
            run("nopen", function() return nearCell("nopen_" .. k .. "_r" .. rep, KINDS[k][1], KINDS[k][2], nil) end)
            run("nwall", function() return nearCell("nwall_" .. k .. "_r" .. rep, KINDS[k][1], KINDS[k][2], "wall") end)
            run("ndoor", function() return nearCell("ndoor_" .. k .. "_r" .. rep, KINDS[k][1], KINDS[k][2], "door") end)
        end
    end
end
for rep = 1, N(8, 1) do
    local ang = (rep - 1) * math.pi / 4 + 0.3
    for _, k in ipairs({ "sh", "sp" }) do
        run("prone", function() return field("prone_" .. k .. "_r" .. rep, KINDS[k][1], KINDS[k][2], ang, { prone = true, max = 900 }) end)
    end
    run("ghost", function() return field("ghost_sh_r" .. rep, 3, false, ang, { ghost = true, max = 600 }) end)
end
local SIDES = { front = { 3, 0 }, left = { 0, -3 }, right = { 0, 3 }, back = { -3, 0 } }
for rep = 1, N(8, 1) do
    for _, side in ipairs({ "front", "left", "right", "back" }) do
        local o = SIDES[side]
        run("shove", function() return trial({ tag = "shove_" .. side .. "_r" .. rep, option = 3, px = C.x, py = C.y, zx = C.x + o[1], zy = C.y + o[2], shove = true, face = { 1, 0 }, max = 900 }) end)
    end
end
if not alive then Pz.log({ ev = "player_stuck_down" }) end
cleanup()
if not Pz.suite then Pz.done() end
