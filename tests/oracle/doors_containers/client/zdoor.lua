-- Client script (solo world): what a chasing zombie does at a door or a window of a one-square cell the player stands in.
-- The cell has thumpable walls of very high health on three sides; the fourth side (west) is the variant: a door or a window in some state.
-- One zombie, made aware of the player, stands 5 squares west on the door's row. Every 20 updates one event line gives its state, position, target and the object's state.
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
    wall(CX, CY, true)          -- north edge of the cell square
    wall(CX, CY + 1, true)      -- south edge
    wall(CX + 1, CY, false)     -- east edge
end
local function planks(obj, n)
    local b = IsoBarricade.AddBarricadeToObject(obj, false)
    for _ = 1, n do b:addPlank(p, instanceItem("Base.Plank")) end
    return b
end
local VARIANTS = {
    { tag = "door_late_closed",  kind = "door", late = {} },
    { tag = "door_late_locked",  kind = "door", late = { locked = true } },
    { tag = "door_late_4planks", kind = "door", late = { planks = 4 } },
    { tag = "door_late_metal",   kind = "door", late = { metal = true } },
    { tag = "window_open",       kind = "window", open = true },
    { tag = "window_4planks",    kind = "window", planks = 4, rows = 90 },
    { tag = "window_closed",     kind = "window", rows = 90 },
}
local function run(v, repeatNo)
    cleanup()
    Pz.wait(10)
    buildCell()
    local s = SQ(CX, CY)
    local obj
    if v.kind == "door" then
        obj = IsoDoor.new(cell, s, getSprite("fixtures_doors_01_0"), false)
        s:AddSpecialObject(obj)
        obj:setLocked(v.locked and true or false) obj:setLockedByKey(false)
        if (v.open or v.late) and not obj:IsOpen() then Pz.call(obj, "ToggleDoorSilent") end
    else
        obj = IsoWindow.new(cell, s, getSprite("fixtures_windows_01_0"), false)
        s:AddSpecialObject(obj)
        obj:setIsLocked(false)
        if v.open then Pz.call(obj, "ToggleWindow", p) end
        if v.smashed then Pz.call(obj, "smashWindow", false) end
    end
    local bar
    if v.planks then bar = planks(obj, v.planks) end
    if v.metal then bar = IsoBarricade.AddBarricadeToObject(obj, false) bar:addMetal(p, instanceItem("Base.SheetMetal")) end
    s:RecalcAllWithNeighbours(true)
    Pz.wait(20)
    local tag = v.tag .. "_" .. repeatNo
    Pz.log({ ev = "variant", tag = tag, hp0 = Pz.call(obj, "getHealth"), bar_hp0 = bar and Pz.call(bar, "getHealth") or -1 })
    local z = Pz.addZombie(CX - 4.5, CY + 0.5, 0, "Generic01", false)
    if not z then Pz.log({ ev = "nozombie", tag = tag }) return end
    Pz.call(z, "setForwardDirection", Vector2.new(1, 0))
    Pz.call(z, "spotted", p, true)
    Pz.track({ z })
    Pz.rec(tag)
    local n0 = Pz.n()
    local inside, dead = false, false
    local kicks = 0
    local closed = false
    for t = 1, (v.rows or 60) do
        Pz.wait(20)
        local zx, zy = z:getX() - CX, z:getY() - CY
        local row = { ev = "zd", tag = tag, t = Pz.n() - n0, zx = zx, zy = zy, zstate = Pz.call(z, "getCurrentStateName"), zhp = Pz.call(z, "getHealth"),
                      zthump = Pz.call(z, "getThumpTarget") ~= nil, zalive = not Pz.call(z, "isDead") }
        local present = false
        local objs = SQ(CX, CY):getObjects()
        for i = 0, objs:size() - 1 do if objs:get(i) == obj then present = true end end
        row.present = present
        if v.kind == "door" then row.open = obj:IsOpen() row.locked = Pz.call(obj, "isLocked") else row.open = Pz.call(obj, "IsOpen") row.smashed = Pz.call(obj, "isSmashed") end
        row.hp = Pz.call(obj, "getHealth")
        if bar then row.bar_hp = Pz.call(bar, "getHealth") row.bar_planks = Pz.call(bar, "getNumPlanks") end
        row.sbar = Pz.call(obj, "isBarricaded")
        row.kicks = kicks
        if v.late and not closed and zx > -2.4 then
            closed = true
            Pz.call(obj, "ToggleDoorSilent")
            if v.late.locked then obj:setLocked(true) end
            if v.late.planks then bar = planks(obj, v.late.planks) end
            if v.late.metal then bar = IsoBarricade.AddBarricadeToObject(obj, false) bar:addMetal(p, instanceItem("Base.SheetMetal")) end
            s:RecalcAllWithNeighbours(true)
            row.closed_now = true
        end
        if row.zstate == "ZombieIdleState" and zx < -0.9 then
            kicks = kicks + 1
            pcall(function() addSound(nil, CX + 0.5, CY + 0.5, 0, 40, 100) end)
            Pz.call(z, "pathToLocation", CX + 0.5, CY + 0.5, 0)
        end
        Pz.log(row)
        if zx > 0.3 then inside = true break end
        if Pz.call(p, "isDead") then dead = true break end
    end
    Pz.log({ ev = "variant_end", tag = tag, inside = inside, dead = dead, updates = Pz.n() - n0 })
    Pz.rec(nil)
    Pz.track({})
    M.removeZombie(z)
    Pz.wait(30)
end
for rep = 1, 1 do
    for _, v in ipairs(VARIANTS) do
        run(v, rep)
        if not M.upright() then Pz.log({ ev = "player_down" }) break end
    end
end
cleanup()
Pz.done()
