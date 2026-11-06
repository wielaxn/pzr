-- What lies on the squares of the eight arms of the field: the sprite names of every object, whether the square is free, moving objects (animals) on it.
-- One event per arm. The slow and blocked stretches of the gait runs are read against these.
local M = Pz.lib("lib.lua")
M.quiet(false)
local C = M.CENTRE
local ARMS = { N = { 0, -1 }, NE = { 1, -1 }, E = { 1, 0 }, SE = { 1, 1 }, S = { 0, 1 }, SW = { -1, 1 }, W = { -1, 0 }, NW = { -1, -1 } }
local LENGTH = 14

Pz.tpHold(C.x, C.y, 0, 60)
Pz.wait(30)
for name, v in pairs(ARMS) do
    local squares = {}
    for k = 1, LENGTH do
        local x, y = math.floor(C.x + v[1] * k), math.floor(C.y + v[2] * k)
        local sq = getCell():getGridSquare(x, y, 0)
        local entry = { k = k, x = x, y = y }
        if sq then
            local names, objs = {}, sq:getObjects()
            for i = 0, objs:size() - 1 do
                local spr = objs:get(i):getSprite()
                names[#names + 1] = spr and spr:getName() or "?"
            end
            entry.names, entry.free, entry.solid, entry.moving = names, sq:isFree(false), sq:isSolid(), sq:getMovingObjects():size()
        end
        squares[#squares + 1] = entry
    end
    Pz.log({ ev = "field_arm", arm = name, squares = squares })
end
Pz.log({ ev = "field_done", animals = Pz.call(getCell(), "getObjectList") and getCell():getObjectList():size() or -1 })
if not Pz.suite then Pz.done() end
