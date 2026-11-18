-- ZC-RUN-1b (stock client, solo world; harness author; spec sim/zombie-catalogue.md ZC4): the shove timed to the bite. Run 1 spammed the shove key and few attacks reached the bite
-- update inside a shove; here the shove key is pressed at a set number of updates K after the zombie's attack starts (the bite lands 33 updates after the start, run 1), so the shove is in
-- progress at the bite update. One zombie, 3 squares from the standing player on the front, left, right or back side (the player faces east); the zombie is made aware; per update rows as in run 1.
-- Tags shoveK<K>_<side>_r<n>. Events as in run 1 (trial_start, aux, wound, trial_end) plus shove_press (update of the press relative to the attack start).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label zc_run1b --script tests/oracle/motion/zc_run1b.lua --seconds 2400
-- Report: python3 tests/oracle/motion/zc_run1b_report.py .local/motion/<run>/mod_output.jsonl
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
    Pz.mouse(1100, 360) Pz.wait(20)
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
        if spec.shoveK and firstAttack and not shoveHeld and not spec.pressed and Pz.n() - firstAttack >= spec.shoveK then
            Pz.key("space", true) shoveHeld = true spec.pressed = Pz.n()
            Pz.log({ ev = "shove_press", tag = spec.tag, k = Pz.n() - firstAttack })
        elseif shoveHeld and Pz.n() - spec.pressed >= 3 then
            Pz.key("space", false) shoveHeld = false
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
        if firstAttack and Pz.n() - firstAttack > 90 then break end
        if idle > IDLE_GIVE_UP then break end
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

local SIDES = { front = { 3, 0 }, left = { 0, -3 }, right = { 0, 3 }, back = { -3, 0 } }
local alive = true
for rep = 1, N(4, 1) do
    for _, K in ipairs({ 8, 18, 28 }) do
        for _, side in ipairs({ "front", "left", "right", "back" }) do
            local o = SIDES[side]
            if alive then
                alive = trial({ tag = "shoveK" .. K .. "_" .. side .. "_r" .. rep, option = 3, px = C.x, py = C.y, zx = C.x + o[1], zy = C.y + o[2], shoveK = K, face = { 1, 0 }, max = 600 })
            end
        end
    end
end
cleanup()
if not Pz.suite then Pz.done() end
