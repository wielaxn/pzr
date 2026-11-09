-- Second server-side probe of the knowledge grid: the unit rounding at unit indices that are multiples of 32 (counted from the world's minimum cell), the world corner,
-- clearing one flag, and (when the sandbox option Map.MapAllKnown is on) the initial state and the saved file. spec/ui/map-knowledge.md K2, K6, KF1.
-- Run: python3 tools/oracle/sim.py --script tests/oracle/map/probes/knowledge2.lua --id map_knowledge2 --keep-scratch [--sandbox Map={MapAllKnown=true}]
local ctx = ...
local v = WorldMapVisited.getInstance()
local ox, oy = v:getMinX() * 256, v:getMinY() * 256

local function probe(tag, x0, y0, x1, y1, step)
	local rows = {}
	for y = y0, y1, step do
		local line = {}
		for x = x0, x1, step do line[#line + 1] = (v:isVisited(x, y) and 1 or 0) + (v:isKnown(x, y) and 2 or 0) end
		rows[#rows + 1] = table.concat(line, "")
	end
	ctx.emit({ kind = "visited", tag = tag, x0 = x0, y0 = y0, step = step, rows = rows })
end
ctx.emit({ kind = "visited", tag = "meta", minX = v:getMinX(), minY = v:getMinY(), length = WorldMapVisited.getVisitedLength() })
local known = 0
for y = oy, oy + 4096, 256 do for x = ox, ox + 4096, 256 do if v:isKnown(x, y) then known = known + 1 end end end
ctx.emit({ kind = "fact", tag = "initial-known-samples", count = known, of = 17 * 17 })
v:forget()
for _, k in ipairs({ 1, 2, 31, 33 }) do
	-- a box whose last square lies in unit 32 * k (relative); the first square 40 squares before
	local last = ox + 32 * 32 * k + 5
	v:setVisitedInSquares(last - 40, oy + 100, last, oy + 140)
	probe("quirk-unit-" .. (32 * k), last - 64, oy + 96, last + 32, oy + 144, 4)
	v:forget()
end
-- the same box but ending in the last square of the previous unit and the first of the next
local edge = ox + 32 * 32 + 31
v:setVisitedInSquares(edge - 40, oy + 100, edge, oy + 140) probe("last-square-of-unit-31", edge - 64, oy + 96, edge + 40, oy + 144, 4) v:forget()
edge = ox + 32 * 32
v:setVisitedInSquares(edge - 40, oy + 100, edge, oy + 140) probe("end-on-unit-32-start", edge - 64, oy + 96, edge + 40, oy + 144, 4) v:forget()
-- world corner
v:setVisitedInSquares(ox - 100, oy - 100, ox + 40, oy + 40) probe("corner-min", ox - 32, oy - 32, ox + 64, oy + 64, 4) v:forget()
-- clearing one flag keeps the other
v:setKnownInSquares(ox + 300, oy + 300, ox + 360, oy + 340)
v:setVisitedInSquares(ox + 320, oy + 310, ox + 340, oy + 330)
v:clearKnownInSquares(ox + 300, oy + 300, ox + 360, oy + 340) probe("clear-known-keeps-visited", ox + 288, oy + 288, ox + 384, oy + 352, 4) v:forget()
-- cell forms
v:setKnownInCells(v:getMinX() + 3, v:getMinY() + 3, v:getMinX() + 3, v:getMinY() + 3) probe("cell-known-single", ox + 700, oy + 700, ox + 1100, oy + 1100, 32) v:forget()
v:setVisitedInCells(v:getMinX() + 3, v:getMinY() + 3, v:getMinX() + 3, v:getMinY() + 3) probe("cell-visited-single-empty", ox + 700, oy + 700, ox + 1100, oy + 1100, 32) v:forget()
-- an all-known world keeps visited clear
probe("initial-state", ox + 600, oy + 600, ox + 700, oy + 700, 16)
-- save the grid for the file check (pattern: visited block, known block, both block, relative to the minimum cell)
v:forget()
v:setVisitedInSquares(ox + 1000, oy + 1000, ox + 1200, oy + 1100)
v:setKnownInSquares(ox + 1400, oy + 1000, ox + 1600, oy + 1100)
v:setKnownInSquares(ox + 1800, oy + 1000, ox + 2000, oy + 1100) v:setVisitedInSquares(ox + 1800, oy + 1000, ox + 2000, oy + 1100)
pcall(function() v:save() end)
ctx.emit({ kind = "fact", tag = "saved", ox = ox, oy = oy })
