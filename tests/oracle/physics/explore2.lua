-- Physics exploration 2: find the longest straight street east-west near the spawn, put a car on it, drive with W.
local P = Pz.lib("plib.lua")
P.quiet()
Pz.rec("explore2")
local p = Pz.player()
local X0, X1, Y0, Y1 = 10600, 11300, 9458, 9470
local grid = P.scan(X0, X1, Y0, Y1, 60)
local best = P.longestEastWest(grid, X0, X1, Y0, Y1)
Pz.log({ ev = "best", len = best.len, y = best.y, from = best.from, to = best.to })
local rows = {}
for y = Y0, Y1 do
    local r = {}
    for x = X0, X1, 4 do r[#r + 1] = grid[y][x] and "R" or "." end
    rows[#rows + 1] = table.concat(r)
end
Pz.log({ ev = "roadmap", x0 = X0, y0 = Y0, step = 4, rows = rows })
if best.len > 30 then
    local sx, sy = best.from + 6, best.y
    Pz.tpHold(sx, sy, 0, 30, 14)
    local veh = P.spawn("Base.CarNormal", sx, sy, IsoDirections.E)
    Pz.wait(90)
    Pz.log({ ev = "spawned", x = veh:getX(), y = veh:getY(), z = veh:getZ() })
    local ok = P.board(veh, p)
    Pz.log({ ev = "boarded", run = ok, x = veh:getX(), y = veh:getY() })
    local x0 = veh:getX()
    P.drive("accel", veh, { "w" }, 1500, function() return veh:getX() - x0 > best.len - 40 end)
    Pz.log({ ev = "after_accel", spd = veh:getCurrentSpeedKmHour(), x = veh:getX() })
    P.drive("brake", veh, { "space" }, 300, function() return veh:getCurrentSpeedKmHour() < 0.5 end)
    Pz.log({ ev = "after_brake", spd = veh:getCurrentSpeedKmHour(), x = veh:getX() })
end
Pz.done()
