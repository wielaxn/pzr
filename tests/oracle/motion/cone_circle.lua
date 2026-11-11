-- Near circle against tiredness: the squares the player sees whatever the cone says, as a function of the fatigue stat (held at every update) and of the
-- player's place inside its square (so that the centre distances of the neighbouring squares take many values), for two facings (the pointer's direction
-- sets where an idle player looks). Stock client, solo world, open field by day (tests/oracle/motion/lib.lua). One "cs" event per update of a sample, as in
-- cone.lua (a 19 by 19 block of can-see and could-see flags around the player's square, the exact position, the look vector). Checker: cone_report.py --circle.
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local C = M.CENTRE
local HALF = 9
local SETTLE_START = 700
local SETTLE_FATIGUE = 400
local SAMPLE_WAIT = 25          -- updates after a move before the flags are read (the native pass is about 7 updates late)
local SAMPLE_N = 3

local FATIGUE = { 0.0, 0.5, 0.6, 0.65, 0.675, 0.7, 0.725, 0.75, 0.775, 0.8, 0.825, 0.85, 0.875, 0.9, 0.95, 1.0 }
local OFFSETS = { { 0.5, 0.5 }, { 0.9, 0.5 }, { 0.1, 0.5 }, { 0.5, 0.9 }, { 0.5, 0.1 }, { 0.9, 0.9 }, { 0.1, 0.1 }, { 0.75, 0.25 }, { 0.25, 0.75 } }
local POINTERS = { S = { 640 - 148, 360 + 74 }, E = { 640 + 295, 360 + 148 } }   -- screen points whose world direction is south-west-ish / east (what matters is the look vector, logged)

local sampling, sampTag = false, nil
local lookV = Vector2.new()
Pz.spawn(function()
    while true do
        if sampling then
            local c = getCell()
            local px, py = p:getX(), p:getY()
            local bx, by = math.floor(px), math.floor(py)
            local see, could = {}, {}
            for dy = -HALF, HALF do
                for dx = -HALF, HALF do
                    local sq = c:getGridSquare(bx + dx, by + dy, 0)
                    if sq then
                        see[#see + 1] = sq:isCanSee(0) and "1" or "0"
                        could[#could + 1] = sq:isCouldSee(0) and "1" or "0"
                    else
                        see[#see + 1] = "x"
                        could[#could + 1] = "x"
                    end
                end
            end
            local row = { ev = "cs", tag = sampTag, x = px, y = py, bx = bx, by = by, see = table.concat(see), could = table.concat(could) }
            local ok = Pz.call(p, "getLookVector", lookV)
            if ok then row.lx, row.ly = ok:getX(), ok:getY() end
            Pz.log(row)
        end
        Pz.wait(1)
    end
end)

local heldFatigue = nil
Pz.spawn(function()
    while true do
        if heldFatigue ~= nil then
            local stats = Pz.call(p, "getStats")
            if stats then Pz.call(stats, "set", CharacterStat.FATIGUE, heldFatigue) end
        end
        Pz.wait(1)
    end
end)

M.holdHour(12)
Pz.tpHold(C.x, C.y, 0, 60)
Pz.wait(SETTLE_START)
local bx, by = math.floor(C.x), math.floor(C.y)
for _, f in ipairs(FATIGUE) do
    heldFatigue = f
    Pz.log({ ev = "fat", fatigue = f, effective = Pz.call(p, "getEffectiveFatigue"), detection = Pz.call(p, "getDetectionRange") })
    Pz.wait(SETTLE_FATIGUE)
    for pname, pt in pairs(POINTERS) do
        Pz.mouse(pt[1], pt[2])
        for i, off in ipairs(OFFSETS) do
            local x, y = bx + off[1], by + off[2]
            Pz.tpHold(x, y, 0, SAMPLE_WAIT)
            local tag = string.format("circ_%.3f_%s_%d", f, pname, i)
            sampTag = tag
            sampling = true
            Pz.wait(SAMPLE_N)
            sampling = false
        end
    end
end
heldFatigue = nil
if not Pz.suite then Pz.done() end
