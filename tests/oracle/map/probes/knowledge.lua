-- Server-side probe of the map knowledge grid, the map settings and the symbol definitions (spec/ui/map-knowledge.md K1, K2, K5, K6, KF1; map-view.md M5).
-- Run: python3 tools/oracle/sim.py --script tests/oracle/map/probes/knowledge.lua --id map_knowledge --keep-scratch
-- Writes one JSON line per probe grid (kind "visited", same shape as the client experiment `visited`) and some facts (kind "fact").
local ctx = ...
local v = WorldMapVisited.getInstance()

local function probe(tag, x0, y0, x1, y1, step)
	local rows = {}
	for y = y0, y1, step do
		local line = {}
		for x = x0, x1, step do
			line[#line + 1] = (v:isVisited(x, y) and 1 or 0) + (v:isKnown(x, y) and 2 or 0)
		end
		rows[#rows + 1] = table.concat(line, "")
	end
	ctx.emit({ kind = "visited", tag = tag, x0 = x0, y0 = y0, step = step, rows = rows })
end

ctx.emit({ kind = "visited", tag = "meta", minX = v:getMinX(), minY = v:getMinY(), length = WorldMapVisited.getVisitedLength() })
local initialKnown = 0
for y = 0, 16127, 512 do for x = 0, 19967, 512 do if v:isKnown(x, y) then initialKnown = initialKnown + 1 end end end
ctx.emit({ kind = "fact", tag = "initial-known-samples", count = initialKnown, of = 40 * 32 })
v:forget()
probe("after-forget", 10560, 9344, 10752, 9472, 16)
v:setVisitedInSquares(10600, 9400, 10700, 9480) probe("visited-set", 10560, 9344, 10752, 9536, 8)
v:setKnownInSquares(10300, 9400, 10360, 9440) probe("known-set", 10272, 9376, 10400, 9472, 8)
v:clearVisitedInSquares(10620, 9420, 10660, 9460) probe("visited-clear", 10560, 9344, 10752, 9536, 8)
v:setKnownInCells(40, 36, 40, 36) probe("known-cell", 10208, 9184, 10544, 9500, 32)
v:forget() probe("forget-again", 10560, 9344, 10752, 9472, 16)
v:setVisitedInSquares(1000, 1000, 1030, 1030) probe("box-1000-1030", 992, 992, 1056, 1056, 4) v:forget()
v:setVisitedInSquares(1000, 1000, 1024, 1024) probe("box-1000-1024", 992, 992, 1056, 1056, 4) v:forget()
v:setVisitedInSquares(1000, 1000, 1056, 1056) probe("box-1000-1056", 992, 992, 1088, 1088, 4) v:forget()
v:setVisitedInSquares(1005, 1005, 1005, 1050) probe("box-zero-width", 992, 992, 1056, 1056, 4) v:forget()
v:setVisitedInSquares(-500, -500, 100, 100) probe("box-negative", -64, -64, 128, 128, 8) v:forget()
v:setKnownInCells(2, 2, 2, 2) probe("cell-known-2-2", 480, 480, 800, 800, 32) v:forget()
v:setVisitedInCells(2, 2, 3, 3) probe("cell-visited-2-2-to-3-3", 480, 480, 800, 800, 32) v:forget()
-- multiples of 32 in unit index 64 and the world's last row and column
v:setVisitedInSquares(2040, 2040, 2070, 2070) probe("box-2040-2070", 2016, 2016, 2112, 2112, 4) v:forget()
v:setVisitedInSquares(19900, 16000, 19990, 16200) probe("box-world-corner", 19872, 15968, 19968, 16128, 8) v:forget()
v:setKnownInSquares(10300, 9400, 10360, 9440)
v:setVisitedInSquares(10320, 9410, 10340, 9430)
v:clearKnownInSquares(10300, 9400, 10360, 9440) probe("clear-known-keeps-visited", 10272, 9376, 10400, 9472, 8)
v:forget()

-- a pattern saved to the single-player knowledge file (KF1): a visited block, a known block and a both block
v:setVisitedInSquares(10000, 9000, 10200, 9100)
v:setKnownInSquares(10400, 9000, 10600, 9100)
v:setKnownInSquares(10800, 9000, 11000, 9100) v:setVisitedInSquares(10800, 9000, 11000, 9100)
local ok, err = pcall(function() v:save() end)
ctx.emit({ kind = "fact", tag = "saved", ok = ok, err = tostring(err) })

-- map settings (the options, their defaults, the file the game writes)
local s = WorldMapSettings.getInstance()
local rows = {}
for i = 1, s:getOptionCount() do
	local o = s:getOptionByIndex(i - 1)
	local row = { name = o:getName(), type = o:getType(), value = o:getValueAsString() }
	pcall(function() row.default = tostring(o:getDefaultValue()) row.min = o:getMin() row.max = o:getMax() end)
	rows[#rows + 1] = row
end
ctx.emit({ kind = "settings", version = s:getFileVersion(), rows = rows })
s:setDouble("MiniMap.Zoom", 17.25) s:setBoolean("WorldMap.Players", false) s:setDouble("WorldMap.CenterX", 10640.5) s:setDouble("WorldMap.Zoom", 99)
pcall(function() s:save() end)
ctx.emit({ kind = "settings", saved = true, zoomAfterSet = s:getDouble("WorldMap.Zoom", -1), version = s:getFileVersion() })

-- symbol definitions from the shared Lua
local d = MapSymbolDefinitions.getInstance()
local defs = {}
for i = 1, d:getSymbolCount() do
	local e = d:getSymbolByIndex(i - 1)
	defs[#defs + 1] = { e:getId(), e:getTexturePath(), e:getTab(), e:getWidth(), e:getHeight() }
end
ctx.emit({ kind = "fact", tag = "symbol-definitions", count = d:getSymbolCount(), rows = defs })
