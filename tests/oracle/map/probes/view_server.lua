-- Server-side probe of the pane's non-drawing view calls (spec/ui/map-view.md Z2 to Z4, V1): a map pane made without a screen, sized by hand.
-- Run: python3 tools/oracle/sim.py --script tests/oracle/map/probes/view_server.lua --id map_view_server
-- Matrices are only updated when a pane is drawn, so projection calls are not probed here; the zoom range and the centre calls do not need them.
local ctx = ...

local function mkpane(w, h, dataPath)
	local owner = {}
	local m = UIWorldMap.new(owner)
	m:setX(0) m:setY(0) m:setWidth(w) m:setHeight(h)
	local api = m:getAPIv3()
	if dataPath then api:addData(dataPath) end
	return m, api
end

local ok, err = pcall(function()
	local rows = {}
	local sizes = { { 1280, 720 }, { 1920, 1080 }, { 800, 600 }, { 1024, 1024 }, { 300, 300 }, { 150, 150 }, { 2560, 1440 }, { 640, 1000 } }
	for _, sz in ipairs(sizes) do
		local m, api = mkpane(sz[1], sz[2], "media/maps/Muldraugh, KY/worldmap.xml")
		api:setBoundsInSquares(0, 0, 19967, 16127)
		rows[#rows + 1] = { w = sz[1], h = sz[2], base = api:getBaseZoom(), max = api:getMaxZoom(), scale = api:getWorldScale(), dataCount = api:getDataCount(), hasData = api:isDataLoaded() }
	end
	ctx.emit({ kind = "basezoom", rows = rows })
end)
if not ok then ctx.emit({ kind = "error", where = "basezoom", msg = tostring(err) }) end

ctx.tick(120)

ok, err = pcall(function()
	local m, api = mkpane(1280, 720, "media/maps/Muldraugh, KY/worldmap.xml")
	api:setBoundsInSquares(0, 0, 19967, 16127)
	local rows = {}
	local function note(tag) rows[#rows + 1] = { tag = tag, zoom = api:getZoomF(), cx = api:getCenterWorldX(), cy = api:getCenterWorldY(), base = api:getBaseZoom(), max = api:getMaxZoom(), loaded = api:isDataLoaded() } end
	note("start")
	api:resetView() note("reset")
	api:centerOn(-100000, -100000) note("center-far-negative")
	api:centerOn(1e9, 1e9) note("center-far-positive")
	api:centerOn(10640.5, 9400.25) note("center-frac")
	api:moveView(10.9, -10.9) note("moveView-frac")
	api:moveView(-3.5, 3.5) note("moveView-neg")
	api:setZoom(0) note("zoom-0")
	api:setZoom(99) note("zoom-99")
	api:setMaxZoom(30) note("maxzoom-30")
	api:setZoom(30) note("zoom-30")
	api:setMaxZoom(-5) note("maxzoom-neg")
	api:setMaxZoom(18) note("maxzoom-18")
	api:setZoom(17.3) note("zoom-17.3")
	api:setBoolean("InfiniteZoom", true) note("infinite-on")
	api:setZoom(0) note("infinite-zoom-0")
	api:setZoom(40) note("infinite-zoom-40")
	api:setBoolean("InfiniteZoom", false) note("infinite-off")
	api:setBoolean("ClampBaseZoomToPoint5", false) api:resetView() note("noclamp-reset")
	api:setBoolean("ClampBaseZoomToPoint5", true)
	api:setDisplayedArea(10000, 9000, 10500, 9500) note("displayedArea")
	-- small maps (loot maps): bounds of 880 by 730 squares
	api:setBoundsInSquares(9700, 12470, 10579, 13199) note("loot-bounds")
	api:resetView() note("loot-reset")
	api:setBoolean("ClampBaseZoomToPoint5", false) api:resetView() note("loot-reset-noclamp")
	ctx.emit({ kind = "clamp", rows = rows })
	-- options as the pane reports them
	local opts = {}
	for i = 1, api:getOptionCount() do
		local o = api:getOptionByIndex(i - 1)
		local row = { name = o:getName(), type = o:getType(), value = o:getValueAsString() }
		pcall(function() row.default = tostring(o:getDefaultValue()) row.min = o:getMin() row.max = o:getMax() end)
		opts[#opts + 1] = row
	end
	ctx.emit({ kind = "inventory", what = "options", rows = opts })
	local bounds = { api:getMinXInCells(), api:getMinYInCells(), api:getMaxXInCells(), api:getMaxYInCells(), api:getWidthInCells(), api:getHeightInCells() }
	ctx.emit({ kind = "fact", tag = "loot-bounds-in-cells", v = bounds })
	api:setBoundsFromWorld()
	ctx.emit({ kind = "inventory", what = "map", cells = { api:getMinXInCells(), api:getMinYInCells(), api:getMaxXInCells(), api:getMaxYInCells() },
		squares = { api:getMinXInSquares(), api:getMinYInSquares(), api:getMaxXInSquares(), api:getMaxYInSquares() }, data = { api:getDataFileByIndex(0) }, images = api:getImagesCount() })
end)
if not ok then ctx.emit({ kind = "error", where = "clamp", msg = tostring(err) }) end
