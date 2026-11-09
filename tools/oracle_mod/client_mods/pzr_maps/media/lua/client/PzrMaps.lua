-- pzr_maps: experiments on the stock world map and minimap, driven from a command file.
-- Input:  <cachedir>/Lua/pzr_maps_cmds.txt, one experiment per line: "run|<name>|key=value;key=value".
-- Output: <cachedir>/Lua/pzr_maps_out.txt, one JSON object per line (kind inventory, proj, anim, ..., shot, done).
-- Acknowledgement of a screenshot request: the runner appends "shot|<name>" to <cachedir>/Lua/pzr_maps_ack.txt.
-- The mod only calls functions the shipped Lua can call (the Lua-visible API) and reads values back; nothing is written to the game.
require "ISUI/ISUIElement"
local OUT, CMDS, ACK = "pzr_maps_out.txt", "pzr_maps_cmds.txt", "pzr_maps_ack.txt"
local frame, inGame, gameStartFrame = 0, false, 0
local state, stateFrame = "boot", 0
local queue, current = {}, nil
local say, emit

-- ---------------------------------------------------------------- helpers
say = function(msg) print("[pzr_maps] f=" .. frame .. " " .. msg) end

local function jstr(s) return '"' .. tostring(s):gsub('[%c"\\]', function(c) return string.format("\\u%04x", c:byte()) end) .. '"' end
local function isEmpty(t)
	for _ in pairs(t) do return false end
	return true
end
local function json(v)
	local t = type(v)
	if t == "number" then
		if v ~= v or v == math.huge or v == -math.huge then return "null" end
		if v == math.floor(v) and math.abs(v) < 1e9 then return string.format("%d", v) end
		return string.format("%.9g", v)
	elseif t == "boolean" then return tostring(v)
	elseif t == "string" then return jstr(v)
	elseif t == "table" then
		if v[1] ~= nil or isEmpty(v) then
			local parts = {}
			for i = 1, #v do parts[i] = json(v[i]) end
			return "[" .. table.concat(parts, ",") .. "]"
		end
		local keys = {}
		for k in pairs(v) do keys[#keys + 1] = k end
		table.sort(keys)
		local parts = {}
		for _, k in ipairs(keys) do parts[#parts + 1] = jstr(k) .. ":" .. json(v[k]) end
		return "{" .. table.concat(parts, ",") .. "}"
	end
	return "null"
end

emit = function(tbl)
	tbl.f = frame
	tbl.ms = getTimestampMs and tostring(getTimestampMs()) or "0"
	local w = getFileWriter(OUT, true, true)
	if not w then return end
	w:write(json(tbl) .. "\n")
	w:close()
end

local function split(text, sep)
	local out = {}
	for piece in string.gmatch(text .. sep, "(.-)" .. sep:gsub("%p", "%%%0")) do out[#out + 1] = piece end
	return out
end

local function readLines(name)
	local r = getFileReader(name, false)
	if not r then return nil end
	local lines = {}
	local line = r:readLine()
	while line do lines[#lines + 1] = line line = r:readLine() end
	r:close()
	return lines
end

local function parseArgs(text)
	local a = {}
	if not text or text == "" then return a end
	for _, kv in ipairs(split(text, ";")) do
		local k, v = kv:match("^([%w_]+)=(.*)$")
		if k then a[k] = tonumber(v) or v end
	end
	return a
end

local function numbers(text)
	local out = {}
	for _, piece in ipairs(split(text, ",")) do
		local n = tonumber(piece)
		if n then out[#out + 1] = n end
	end
	return out
end

local function acked(token)
	local lines = readLines(ACK)
	if not lines then return false end
	for _, l in ipairs(lines) do if l == token then return true end end
	return false
end

local function player() return getPlayer() end

-- ---------------------------------------------------------------- map pane (a UIWorldMap of any size, built like the stock panes)
PzrMapPane = ISUIElement:derive("PzrMapPane")

function PzrMapPane:instantiate()
	self.javaObject = UIWorldMap.new(self)
	self.mapAPI = self.javaObject:getAPIv3()
	self.mapAPI:setMapItem(MapItem.getSingleton())
	self.javaObject:setX(self.x)
	self.javaObject:setY(self.y)
	self.javaObject:setWidth(self.width)
	self.javaObject:setHeight(self.height)
	self.javaObject:setAnchorLeft(false)
	self.javaObject:setAnchorRight(false)
	self.javaObject:setAnchorTop(false)
	self.javaObject:setAnchorBottom(false)
	self:createChildren()
end

function PzrMapPane:new(x, y, w, h)
	return ISUIElement.new(self, x, y, w, h)
end

local panes = {}
-- style: "world" (the stock world map's style and data), "mini" (the minimap's: no image pyramid, V1 style).
local function newPane(x, y, w, h, style, hide)
	local pane = PzrMapPane:new(x, y, w, h)
	pane:initialise()
	pane:instantiate()
	local api = pane.mapAPI
	if style == "mini" then
		local dirs = getLotDirectories()
		for i = 1, dirs:size() do
			local file = "media/maps/" .. dirs:get(i - 1) .. "/worldmap.xml"
			if fileExists(file) then api:addData(file) end
			api:endDirectoryData()
			api:addImages("media/maps/" .. dirs:get(i - 1))
		end
		api:setBoundsFromWorld()
		api:setZoom(19)
		api:setBoolean("HideUnvisited", hide)
		api:setBoolean("Players", true)
		api:setBoolean("Symbols", false)
		api:setBoolean("MiniMapSymbols", true)
		api:setBoolean("ImagePyramid", false)
		MapUtils.initDefaultStyleV1(pane)
	else
		MapUtils.initDefaultMapData(pane)
		api:setBoundsFromWorld()
		MapUtils.initDefaultStreetData(pane)
		MapUtils.initDefaultStyleV3(pane)
		MapUtils.overlayPaper(pane)
		api:getSymbolsAPIv2():initDefaultAnnotations()
		api:setBoolean("HideUnvisited", hide)
		api:setBoolean("Players", true)
		api:resetView()
	end
	pane:addToUIManager()
	pane:setVisible(true)
	panes[#panes + 1] = pane
	return pane
end

local function closePanes()
	for _, p in ipairs(panes) do
		pcall(function() p:setVisible(false) p:removeFromUIManager() end)
	end
	panes = {}
end

-- ---------------------------------------------------------------- the experiment runner
-- An experiment is a list of steps: a number waits that many frames, a function runs once (and may return a number of frames to wait,
-- or "shot:NAME" to ask the runner for a screenshot and wait for its acknowledgement), a table { frames = N, each = function } runs
-- the function on each of the next N frames.
local EXP = {}
local steps, stepIndex, waitFrames, recorder, shotName

local function startExperiment(name, args)
	local f = EXP[name]
	if not f then emit({ kind = "error", msg = "no experiment " .. tostring(name) }) return false end
	local ok, list = pcall(f, args)
	if not ok then emit({ kind = "error", experiment = name, msg = tostring(list) }) return false end
	current = { name = name, args = args }
	steps, stepIndex, waitFrames, recorder, shotName = list, 0, 0, nil, nil
	emit({ kind = "begin", experiment = name })
	return true
end

local function finishExperiment()
	closePanes()
	emit({ kind = "done", experiment = current.name })
	current, steps = nil, nil
end

local function stepExperiment()
	if shotName then
		if acked("shot|" .. shotName) then shotName = nil else return end
	end
	if waitFrames > 0 then waitFrames = waitFrames - 1 return end
	if recorder then
		local r = recorder
		local ok, err = pcall(r.each, r.n)
		if not ok then emit({ kind = "error", experiment = current.name, msg = "recorder: " .. tostring(err) }) end
		r.n = r.n + 1
		if r.n >= r.frames then recorder = nil end
		return
	end
	stepIndex = stepIndex + 1
	local s = steps[stepIndex]
	if s == nil then finishExperiment() return end
	local t = type(s)
	if t == "number" then waitFrames = s
	elseif t == "table" then recorder = { frames = s.frames, each = s.each, n = 0 }
	elseif t == "function" then
		local ok, r = pcall(s)
		if not ok then
			emit({ kind = "error", experiment = current.name, step = stepIndex, msg = tostring(r) })
		elseif type(r) == "number" then waitFrames = r
		elseif type(r) == "string" and r:sub(1, 5) == "shot:" then
			shotName = r:sub(6)
			emit({ kind = "shot", experiment = current.name, name = shotName })
		end
	end
end

-- A step that repeats itself (every 10 frames, up to maxFrames) until the condition holds; used to wait for the map data to finish loading.
local function waitUntil(cond, maxFrames)
	local tries = 0
	return function()
		tries = tries + 1
		local ok, r = pcall(cond)
		if not (ok and r) and tries * 10 < maxFrames then
			stepIndex = stepIndex - 1
			return 10
		end
		emit({ kind = "waited", frames = tries * 10, loaded = ok and r or false })
	end
end

-- ---------------------------------------------------------------- facts the experiments read
local function optionRows(api)
	local rows = {}
	for i = 1, api:getOptionCount() do
		local o = api:getOptionByIndex(i - 1)
		local row = { name = o:getName(), type = o:getType(), value = o:getValueAsString() }
		row.default = tostring(o:getDefaultValue())
		if o:getType() == "double" then row.min = o:getMin() row.max = o:getMax() end
		rows[#rows + 1] = row
	end
	return rows
end

local function fillStops(layer)
	local out = {}
	for i = 1, layer:getFillStops() do
		out[#out + 1] = { layer:getFillZoom(i - 1), layer:getFillRed(i - 1), layer:getFillGreen(i - 1), layer:getFillBlue(i - 1), layer:getFillAlpha(i - 1) }
	end
	return out
end

local function layerRows(api)
	local style = api:getStyleAPI()
	local rows = {}
	for i = 1, style:getLayerCount() do
		local l = style:getLayerByIndex(i - 1)
		local t = l:getTypeString()
		local row = { id = l:getID(), type = t, minZoom = l:getMinZoom() }
		if t ~= "Line" then row.fill = fillStops(l) end
		if t == "Polygon" then
			row.filterKey, row.filterValue = l:getFilterKey(), l:getFilterValue()
			row.textures, row.scales = {}, l:getScaleStops()
			for k = 1, l:getTextureStops() do row.textures[k] = { l:getTextureZoom(k - 1), tostring(l:getTexturePath(k - 1)), tostring(l:getTextureScaling(k - 1)) } end
		elseif t == "Texture" then
			row.textures = {}
			for k = 1, l:getTextureStops() do row.textures[k] = { l:getTextureZoom(k - 1), tostring(l:getTexturePath(k - 1)) } end
			row.tile, row.useWorldBounds = l:isTile(), l:isUseWorldBounds()
		elseif t == "Text" then
			row.font, row.lineHeight = tostring(l:getFont()), l:getLineHeight()
		elseif t == "Pyramid" then
			row.pyramid = l:getPyramidFileName()
		end
		rows[#rows + 1] = row
	end
	return rows
end

local function symbolRows(api)
	local s = api:getSymbolsAPIv2()
	local rows = {}
	for i = 1, s:getSymbolCount() do
		local sym = s:getSymbolByIndex(i - 1)
		local row = { x = sym:getWorldX(), y = sym:getWorldY(), ax = sym:getAnchorX(), ay = sym:getAnchorY(), scale = sym:getScale(), rot = sym:getRotation(),
			minZoom = sym:getMinZoom(), maxZoom = sym:getMaxZoom(), rgba = { sym:getRed(), sym:getGreen(), sym:getBlue(), sym:getAlpha() },
			user = sym:isUserDefined(), matchPerspective = sym:isMatchPerspective(), applyZoom = sym:isApplyZoom() }
		if sym:isText() then
			row.type = "text"
			row.text = sym:getUntranslatedText() or sym:getTranslatedText()
			row.layer = sym:getLayerID()
		else
			row.type = "texture"
			row.id = sym:getSymbolID()
		end
		rows[#rows + 1] = row
	end
	return rows
end

-- ---------------------------------------------------------------- experiments
-- inventory: what the stock Lua sets up for the world map: options, style layers, data files, bounds, default annotations.
EXP.inventory = function(a)
	local pane
	return {
		function()
			pane = newPane(0, 0, a.w or 1280, a.h or 720, "world", true)
		end, 5,
		waitUntil(function() return pane.mapAPI:isDataLoaded() end, 1800),
		function()
			local api = pane.mapAPI
			local data = {}
			for i = 1, api:getDataCount() do data[i] = api:getDataFileByIndex(i - 1) end
			emit({ kind = "inventory", what = "map", data = data, images = api:getImagesCount(), dataLoaded = api:isDataLoaded(),
				cells = { api:getMinXInCells(), api:getMinYInCells(), api:getMaxXInCells(), api:getMaxYInCells() },
				squares = { api:getMinXInSquares(), api:getMinYInSquares(), api:getMaxXInSquares(), api:getMaxYInSquares() },
				dataCells = { api:getDataWidthInCells(), api:getDataHeightInCells() }, maxZoom = api:getMaxZoom(), baseZoom = api:getBaseZoom(),
				streetData = api:getStreetsAPI():getStreetDataCount() })
			emit({ kind = "inventory", what = "options", rows = optionRows(api) })
			emit({ kind = "inventory", what = "layers", rows = layerRows(api) })
			emit({ kind = "inventory", what = "symbols", rows = symbolRows(api) })
		end, 2,
	}
end

-- proj: the engine's own world-to-screen numbers at chosen zooms for a pane of the given size, flat and isometric.
EXP.proj = function(a)
	local w, h = a.w or 1280, a.h or 720
	local zooms = numbers(a.zooms or "12,14,16,18")
	local cx, cy = a.cx or 10640, a.cy or 9400
	local pane
	local steps = {
		function() pane = newPane(a.x or 0, a.y or 0, w, h, a.style or "world", false) end, 3,
		waitUntil(function() return pane.mapAPI:isDataLoaded() end, 1800),
	}
	local offsets = { { 0, 0 }, { 100, 0 }, { 0, 100 }, { 100, 100 }, { -250, 40 }, { 1000, -700 } }
	for _, iso in ipairs({ true, false }) do
		for _, z in ipairs(zooms) do
			steps[#steps + 1] = function()
				local api = pane.mapAPI
				api:setBoolean("Isometric", iso)
				api:setZoom(z)
				api:centerOn(cx, cy)
			end
			steps[#steps + 1] = 200   -- the isometric change blends for 175 ms
			steps[#steps + 1] = function()
				local api = pane.mapAPI
				local row = { kind = "proj", w = w, h = h, iso = iso, zoomAsked = z, zoom = api:getZoomF(), base = api:getBaseZoom(), max = api:getMaxZoom(),
					scale = api:getWorldScale(), cx = api:getCenterWorldX(), cy = api:getCenterWorldY(), pts = {}, back = {} }
				for _, o in ipairs(offsets) do
					row.pts[#row.pts + 1] = { o[1], o[2], api:worldToUIX(cx + o[1], cy + o[2]), api:worldToUIY(cx + o[1], cy + o[2]) }
				end
				for _, u in ipairs({ { w / 2, h / 2 }, { 0, 0 }, { w - 1, h - 1 }, { 100, 50 } }) do
					row.back[#row.back + 1] = { u[1], u[2], api:uiToWorldX(u[1], u[2]), api:uiToWorldY(u[1], u[2]) }
				end
				row.origin = { api:worldOriginX(), api:worldOriginY() }
				emit(row)
			end
		end
	end
	return steps
end

-- baseZoom: base zoom and the unzoomed picture for several pane sizes.
EXP.basezoom = function(a)
	local sizes = { { 1280, 720 }, { 1920, 1080 }, { 800, 600 }, { 1024, 1024 }, { 300, 300 }, { 150, 150 }, { 2560, 1440 }, { 640, 1000 } }
	local steps = {}
	local pane
	for _, sz in ipairs(sizes) do
		steps[#steps + 1] = function() pane = newPane(0, 0, sz[1], sz[2], "world", false) end
		steps[#steps + 1] = 4
		steps[#steps + 1] = function()
			local api = pane.mapAPI
			api:resetView()
			emit({ kind = "basezoom", w = sz[1], h = sz[2], base = api:getBaseZoom(), zoom = api:getZoomF(), scale = api:getWorldScale(),
				cx = api:getCenterWorldX(), cy = api:getCenterWorldY(), max = api:getMaxZoom(),
				mapSquares = { api:getWidthInSquares(), api:getHeightInSquares() } })
			closePanes()
		end
	end
	return steps
end

-- zoomanim: zoomAt with positive and negative deltas; the displayed zoom and the centre on every frame.
EXP.zoomanim = function(a)
	local w, h = a.w or 1280, a.h or 720
	local pane
	local log = {}
	local function sample(tag)
		return function(n)
			local api = pane.mapAPI
			emit({ kind = "anim", tag = tag, n = n, zoom = api:getZoomF(), cx = api:getCenterWorldX(), cy = api:getCenterWorldY(),
				wx = api:uiToWorldX(a.mx or 200, a.my or 150), wy = api:uiToWorldY(a.mx or 200, a.my or 150) })
		end
	end
	return {
		function() pane = newPane(0, 0, w, h, "world", false) end, 3,
		function() pane.mapAPI:setZoom(15) pane.mapAPI:centerOn(10640, 9400) end, 5,
		function() pane.mapAPI:zoomAt(a.mx or 200, a.my or 150, -2) end,
		{ frames = 90, each = sample("in2") }, 10,
		function() pane.mapAPI:zoomAt(a.mx or 200, a.my or 150, 1) end,
		{ frames = 60, each = sample("out1") }, 10,
		function() pane.mapAPI:zoomAt(a.mx or 200, a.my or 150, -1) end,
		{ frames = 60, each = sample("in1") }, 10,
		function() pane.mapAPI:zoomAt(a.mx or 200, a.my or 150, -9) end,
		{ frames = 150, each = sample("in9") }, 10,
		function() pane.mapAPI:zoomAt(a.mx or 200, a.my or 150, 30) end,
		{ frames = 400, each = sample("out30") },
	}
end

-- clamp: pan and zoom outside the allowed ranges.
EXP.clamp = function(a)
	local pane
	return {
		function() pane = newPane(0, 0, a.w or 1280, a.h or 720, "world", false) end, 3,
		function()
			local api = pane.mapAPI
			local rows = {}
			local function note(tag) rows[#rows + 1] = { tag = tag, zoom = api:getZoomF(), cx = api:getCenterWorldX(), cy = api:getCenterWorldY(), base = api:getBaseZoom(), max = api:getMaxZoom() } end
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
			api:setBoolean("ClampBaseZoomToPoint5", false)
			api:resetView() note("noclamp-reset")
			api:setBoolean("ClampBaseZoomToPoint5", true)
			api:setDisplayedArea(10000, 9000, 10500, 9500) note("displayedArea")
			api:setBoundsInSquares(9700, 12470, 10579, 13199) note("loot-bounds")
			api:resetView() note("loot-reset")
			api:setBoolean("ClampBaseZoomToPoint5", false) api:resetView() note("loot-reset-noclamp")
			emit({ kind = "clamp", rows = rows })
		end, 2,
	}
end

-- transition: transitionTo, sampled on every frame.
EXP.transition = function(a)
	local pane
	return {
		function() pane = newPane(0, 0, a.w or 1280, a.h or 720, "world", false) end, 3,
		function() pane.mapAPI:setZoom(14) pane.mapAPI:centerOn(10000, 9000) end, 5,
		function() pane.mapAPI:transitionTo(11000, 10000, 17) end,
		{ frames = 100, each = function(n)
			local api = pane.mapAPI
			emit({ kind = "anim", tag = "transition", n = n, zoom = api:getZoomF(), cx = api:getCenterWorldX(), cy = api:getCenterWorldY() })
		end },
	}
end

-- visited: the knowledge grid's API and the rule that a player standing somewhere reveals around them.
EXP.visited = function(a)
	local v
	local function probe(tag, x0, y0, x1, y1, step)
		local rows = {}
		for y = y0, y1, step do
			local line = {}
			for x = x0, x1, step do
				line[#line + 1] = (v:isVisited(x, y) and 1 or 0) + (v:isKnown(x, y) and 2 or 0)
			end
			rows[#rows + 1] = table.concat(line, "")
		end
		emit({ kind = "visited", tag = tag, x0 = x0, y0 = y0, step = step, rows = rows })
	end
	return {
		function()
			v = WorldMapVisited.getInstance()
			emit({ kind = "visited", tag = "meta", minX = v:getMinX(), minY = v:getMinY(), length = WorldMapVisited.getVisitedLength() })
			v:forget()
		end, 3,
		function() probe("after-forget", 10560, 9344, 10752, 9472, 16) end,
		function() v:setVisitedInSquares(10600, 9400, 10700, 9480) probe("visited-set", 10560, 9344, 10752, 9536, 8) end,
		function() v:setKnownInSquares(10300, 9400, 10360, 9440) probe("known-set", 10272, 9376, 10400, 9472, 8) end,
		function() v:clearVisitedInSquares(10620, 9420, 10660, 9460) probe("visited-clear", 10560, 9344, 10752, 9536, 8) end,
		function() v:setKnownInCells(40, 36, 40, 36) probe("known-cell", 10208, 9184, 10544, 9500, 32) end,
		function() v:forget() probe("forget-again", 10560, 9344, 10752, 9472, 16) end,
		-- unit rounding of a box: ends on and next to multiples of 32 squares, and the unit index that is a multiple of 32 (square 1024 and 2048 of the world)
		function()
			v:forget()
			v:setVisitedInSquares(1000, 1000, 1030, 1030)
			probe("box-1000-1030", 992, 992, 1056, 1056, 4)
			v:forget()
			v:setVisitedInSquares(1000, 1000, 1024, 1024)
			probe("box-1000-1024", 992, 992, 1056, 1056, 4)
			v:forget()
			v:setVisitedInSquares(1000, 1000, 1056, 1056)
			probe("box-1000-1056", 992, 992, 1088, 1088, 4)
			v:forget()
			v:setVisitedInSquares(1005, 1005, 1005, 1050)
			probe("box-zero-width", 992, 992, 1056, 1056, 4)
			v:forget()
			v:setVisitedInSquares(-500, -500, 100, 100)
			probe("box-negative", -64, -64, 128, 128, 8)
			v:forget()
			v:setKnownInCells(2, 2, 2, 2)
			probe("cell-known-2-2", 480, 480, 800, 800, 32)
			v:forget()
			v:setVisitedInCells(2, 2, 3, 3)
			probe("cell-visited-2-2-to-3-3", 480, 480, 800, 800, 32)
			v:forget()
		end,
	}
end

-- walk: the reveal around the player; the player is moved by hand and the grid read back.
EXP.walk = function(a)
	local v
	local px, py = a.x or 10640, a.y or 9400
	local function setPos(x, y)
		local p = player()
		p:setX(x) p:setY(y) p:setLastX(x) p:setLastY(y)
	end
	local function scan(tag, cx, cy)
		local x0, y0, x1, y1 = cx - 96, cy - 96, cx + 96, cy + 96
		local rows = {}
		for y = y0, y1, 4 do
			local line = {}
			for x = x0, x1, 4 do line[#line + 1] = (v:isVisited(x, y) and 1 or 0) + (v:isKnown(x, y) and 2 or 0) end
			rows[#rows + 1] = table.concat(line, "")
		end
		emit({ kind = "visited", tag = tag, x0 = x0, y0 = y0, step = 4, rows = rows, player = { player():getX(), player():getY() } })
	end
	return {
		function()
			v = WorldMapVisited.getInstance()
			v:forget()
			local p = player()
			p:setGodMod(true) p:setNoClip(true)
			setPos(px + 0.5, py + 0.5)
		end, 40,
		function() scan("at-spawn", px, py) setPos(px + 40.5, py + 0.5) end, 40,
		function() scan("moved-40", px + 40, py) setPos(px + 40.5, py + 47.5) end, 40,
		function() scan("moved-47", px + 40, py + 47) setPos(px + 31.99, py + 0.0) end, 40,
		function() scan("edge-31", px + 31, py) end,
	}
end

-- settings: the map settings object and the file it saves.
EXP.settings = function(a)
	return {
		function()
			local s = WorldMapSettings.getInstance()
			local rows = {}
			for i = 1, s:getOptionCount() do
				local o = s:getOptionByIndex(i - 1)
				local row = { name = o:getName(), type = o:getType(), value = o:getValueAsString() }
				row.default = tostring(o:getDefaultValue())
				if o:getType() == "double" then row.min = o:getMin() row.max = o:getMax() end
				rows[#rows + 1] = row
			end
			emit({ kind = "settings", version = s:getFileVersion(), rows = rows })
			s:setDouble("MiniMap.Zoom", 17.25)
			s:setBoolean("WorldMap.Players", false)
			s:setDouble("WorldMap.CenterX", 10640.5)
			s:save()
			emit({ kind = "settings", saved = true, version = s:getFileVersion() })
		end, 5,
	}
end

-- symbols: user annotations on the world map, then saved to the world-map symbol file.
EXP.symbols = function(a)
	local pane
	return {
		function() pane = newPane(0, 0, 1280, 720, "world", false) end, 3,
		function()
			local s = pane.mapAPI:getSymbolsAPIv2()
			local t = s:addUntranslatedText("Hello Map", "text-note", 10640, 9400)
			t:setRGBA(1, 0, 0, 1)
			t:setAnchor(0.5, 0.5)
			t:setScale(1.0)
			t:setRotation(30)
			local t2 = s:addUntranslatedText("Second Note", "text-town", 10700, 9420)
			t2:setRGBA(0, 0.5, 1, 1)
			local x = s:addTexture("Skull", 10600, 9380)
			x:setRGBA(0.2, 0.4, 0.6, 1)
			x:setMinZoom(14)
			x:setMaxZoom(20)
			x:setApplyZoom(false)
			x:setMatchPerspective(true)
			emit({ kind = "symbols", count = s:getSymbolCount(), rows = symbolRows(pane.mapAPI) })
			MapItem.SaveWorldMap()
		end, 5,
		function() pane.mapAPI:getSymbolsAPIv2():clearUserAnnotations() end,
	}
end

-- screens: the stock world map and minimap as the player sees them, at chosen zooms and positions (screenshots).
local function hideWorldMapChrome(map)
	map.symbolsUI:setVisible(false)
	map.keyUI:setVisible(false)
	map.buttonPanel:setVisible(false)
end

EXP.worldscreens = function(a)
	local points = a.points and split(a.points, "/") or { "10640,9400,16" }
	local steps = {}
	local first = true
	steps[#steps + 1] = function()
		ISWorldMap.ShowWorldMap(0, nil, nil, nil)
		local map = ISWorldMap_instance
		hideWorldMapChrome(map)
		-- the stock panel is reused by every experiment: put the stock style and every option the experiments change back first
		MapUtils.initDefaultStyleV3(map)
		MapUtils.overlayPaper(map)
		map.mapAPI:setBoolean("Features", true)
		map.mapAPI:setBoolean("Symbols", a.nosymbols ~= 1)
		map.mapAPI:setBoolean("ShowStreetNames", a.nostreets ~= 1)
		map.mapAPI:setBoolean("WorldBounds", a.nobounds ~= 1)
		map.mapAPI:setBoolean("ImagePyramid", a.nopyramid ~= 1)
		map.mapAPI:setBoolean("Isometric", a.iso == 1)
		map.mapAPI:setBoolean("Players", a.players == 1)
		if a.hide == 0 then map:setHideUnvisitedAreas(false) end
		if a.bright then getCore():setOptionWorldMapBrightness(a.bright) end
		if a.nopaper == 1 then map.mapAPI:getStyleAPI():removeLayerById("paper") end
		if a.nosymbols == 1 then map.mapAPI:setBoolean("Symbols", false) end
		if a.nostreets == 1 then map.mapAPI:setBoolean("ShowStreetNames", false) end
		if a.nobounds == 1 then map.mapAPI:setBoolean("WorldBounds", false) end
		if a.nopyramid == 1 then map.mapAPI:setBoolean("ImagePyramid", false) end
		if a.nofeatures == 1 then map.mapAPI:setBoolean("Features", false) end
		for _, o in ipairs(split(a.bool or "", "+")) do
			local k, v = o:match("^(.-)=(%d)$")
			if k then map.mapAPI:setBoolean(k, v == "1") end
		end
	end
	steps[#steps + 1] = 30
	steps[#steps + 1] = waitUntil(function() return ISWorldMap_instance.mapAPI:isDataLoaded() end, 1800)
	for _, p in ipairs(points) do
		local v = numbers(p)
		steps[#steps + 1] = function()
			local map = ISWorldMap_instance
			map.mapAPI:setZoom(v[3])
			map.mapAPI:centerOn(v[1], v[2])
		end
		steps[#steps + 1] = a.settle or 90
		steps[#steps + 1] = function()
			local map = ISWorldMap_instance
			local api = map.mapAPI
			local name = (a.prefix or "w") .. "_" .. tostring(v[1]) .. "_" .. tostring(v[2]) .. "_" .. tostring(v[3])
			if a.iso == 1 then name = name .. "_iso" end
			emit({ kind = "view", name = name, zoom = api:getZoomF(), cx = api:getCenterWorldX(), cy = api:getCenterWorldY(), scale = api:getWorldScale(),
				w = map.width, h = map.height, iso = api:getBoolean("Isometric"),
				origin = { api:worldOriginX(), api:worldOriginY() },
				pts = {
					{ v[1], v[2], api:worldToUIX(v[1], v[2]), api:worldToUIY(v[1], v[2]) },
					{ v[1] + 64, v[2], api:worldToUIX(v[1] + 64, v[2]), api:worldToUIY(v[1] + 64, v[2]) },
					{ v[1], v[2] + 64, api:worldToUIX(v[1], v[2] + 64), api:worldToUIY(v[1], v[2] + 64) } } })
			return "shot:" .. name
		end
	end
	steps[#steps + 1] = function() ISWorldMap_instance:close() end
	steps[#steps + 1] = 10
	return steps
end

-- panescreens: a pane of the asked size (own panel, not the stock screen) at chosen views, with extras: street hover, markers, user symbols.
-- args: w, h, style (world|mini), points ("x,y,zoom/..."), iso, hide, nopaper, hover ("ux,uy" pane pixel to pick a street at), marker ("x,y,radius,r,g,b,a,blink"), usersyms (1)
EXP.panescreens = function(a)
	local w, h = a.w or 1280, a.h or 720
	local pane
	local points = a.points and split(a.points, "/") or { "10640,9400,16" }
	local steps = {
		function()
			pane = newPane(0, 0, w, h, a.style or "world", a.hide ~= 0 and (a.hide == 1))
			local api = pane.mapAPI
			api:setBoolean("Isometric", a.iso == 1)
			if a.nopaper == 1 then pcall(function() api:getStyleAPI():removeLayerById("paper") end) end
			if a.nosymbols == 1 then api:setBoolean("Symbols", false) end
			if a.nostreets == 1 then api:setBoolean("ShowStreetNames", false) end
			if a.nobounds == 1 then api:setBoolean("WorldBounds", false) end
			if a.players == 1 then api:setBoolean("Players", true) else api:setBoolean("Players", false) end
			for _, o in ipairs(split(a.bool or "", "+")) do
				local k, v = o:match("^(.-)=(%d)$")
				if k then api:setBoolean(k, v == "1") end
			end
			if a.marker then
				local m = numbers(a.marker)
				local mk = api:getMarkersAPI():addGridSquareMarker(m[1], m[2], m[3], m[4], m[5], m[6], m[7])
				mk:setBlink(m[8] == 1)
			end
			if a.usersyms == 1 then
				local sy = api:getSymbolsAPIv2()
				local x0, y0 = numbers(points[1])[1], numbers(points[1])[2]
				local t = sy:addUntranslatedText("Note A", "text-note", x0, y0)
				t:setRGBA(1, 0, 0, 1) t:setAnchor(0.5, 0.5) t:setScale(1.0)
				local t2 = sy:addUntranslatedText("Rot 45", "text-note", x0 + 30, y0 + 10)
				t2:setRGBA(0, 0, 1, 1) t2:setAnchor(0.5, 0.5) t2:setScale(1.0) t2:setRotation(45)
				local t3 = sy:addUntranslatedText("Two<br>Lines", "text-town", x0 - 30, y0 + 20)
				t3:setRGBA(0, 0.6, 0, 1) t3:setAnchor(0, 0) t3:setScale(1.0)
				local ic = sy:addTexture("Skull", x0 + 10, y0 - 30)
				ic:setRGBA(1, 1, 1, 1) ic:setAnchor(0.5, 0.5) ic:setScale(1.0)
				local ic2 = sy:addTexture("Heart", x0 + 12, y0 - 30)
				ic2:setRGBA(1, 0, 0, 1) ic2:setAnchor(0.5, 0.5) ic2:setScale(1.0) ic2:setCollide(true)
				local ic3 = sy:addTexture("Heart", x0 + 12, y0 - 30)
				ic3:setRGBA(0, 0, 1, 1) ic3:setAnchor(0.5, 0.5) ic3:setScale(1.0) ic3:setCollide(true)
				local t5 = sy:addUntranslatedText("Zoomlimited", "text-note", x0 + 50, y0 + 40)
				t5:setRGBA(1, 0, 1, 1) t5:setAnchor(0.5, 0.5) t5:setScale(1.0) t5:setMinZoom(16) t5:setMaxZoom(17)
				local ic4 = sy:addTexture("Star", x0 - 40, y0 - 30)
				ic4:setRGBA(1, 1, 0, 1) ic4:setAnchor(0.5, 0.5) ic4:setScale(1.0) ic4:setMinZoom(16) ic4:setMaxZoom(17)
			end
		end, 30,
		waitUntil(function() return pane.mapAPI:isDataLoaded() end, 1800),
	}
	for _, p in ipairs(points) do
		local v = numbers(p)
		steps[#steps + 1] = function()
			local api = pane.mapAPI
			api:setZoom(v[3])
			api:centerOn(v[1], v[2])
		end
		steps[#steps + 1] = a.settle or 90
		steps[#steps + 1] = function()
			local api = pane.mapAPI
			if a.hover then
				local hv = numbers(a.hover)
				local st = api:getStreetsAPI()
				if st:canPickStreet(hv[1], hv[2]) then
					local street = st:pickStreet(hv[1], hv[2])
					if street then st:setMouseOverStreet(street, api:uiToWorldX(hv[1], hv[2]), api:uiToWorldY(hv[1], hv[2])) end
					emit({ kind = "pick", ux = hv[1], uy = hv[2], street = street and street:getTranslatedText() or false })
				end
			end
			local name = (a.prefix or "p") .. "_" .. tostring(v[1]) .. "_" .. tostring(v[2]) .. "_" .. tostring(v[3])
			local pts = {}
			for _, o in ipairs({ { 0, 0 }, { 100, 0 }, { 0, 100 }, { 100, 100 } }) do
				pts[#pts + 1] = { v[1] + o[1], v[2] + o[2], api:worldToUIX(v[1] + o[1], v[2] + o[2]), api:worldToUIY(v[1] + o[1], v[2] + o[2]) }
			end
			emit({ kind = "view", name = name, zoom = api:getZoomF(), cx = api:getCenterWorldX(), cy = api:getCenterWorldY(), scale = api:getWorldScale(),
				w = w, h = h, iso = api:getBoolean("Isometric"), origin = { api:worldOriginX(), api:worldOriginY() }, pts = pts })
			return "shot:" .. name
		end
	end
	steps[#steps + 1] = function() pane.mapAPI:getSymbolsAPIv2():clearUserAnnotations() end
	return steps
end

EXP.fogscreens = function(a)
	local steps = {}
	local px, py = a.x or 10640, a.y or 9400
	steps[#steps + 1] = function()
		WorldMapVisited.getInstance():forget()
		local p = player()
		p:setGodMod(true) p:setNoClip(true)
	end
	steps[#steps + 1] = 10
	steps[#steps + 1] = function()
		ISWorldMap.ShowWorldMap(0, nil, nil, nil)
		local map = ISWorldMap_instance
		hideWorldMapChrome(map)
		map:setHideUnvisitedAreas(true)
		map.mapAPI:setBoolean("Isometric", false)
		map.mapAPI:setBoolean("Players", false)
		map.mapAPI:setBoolean("Symbols", a.plain == 0)
		map.mapAPI:setBoolean("Features", a.plain == 0)
		map.mapAPI:setBoolean("ImagePyramid", a.plain == 0)
		map.mapAPI:setBoolean("ShowStreetNames", a.plain == 0)
		map.mapAPI:setBoolean("WorldBounds", false)
		pcall(function() map.mapAPI:getStyleAPI():removeLayerById("paper") end)
		map.mapAPI:setZoom(a.zoom or 15)
		map.mapAPI:centerOn(px, py)
		local v = WorldMapVisited.getInstance()
		-- a visited block, a known-only block and an unknown rest
		v:forget()
		v:setVisitedInSquares(px - 100, py - 60, px + 100, py + 60)
		v:setKnownInSquares(px - 260, py - 150, px - 100, py + 150)
		v:setKnownInSquares(px + 100, py - 150, px + 260, py + 150)
	end
	steps[#steps + 1] = waitUntil(function() return ISWorldMap_instance.mapAPI:isDataLoaded() end, 1800)
	steps[#steps + 1] = 90
	steps[#steps + 1] = function()
		local api = ISWorldMap_instance.mapAPI
		emit({ kind = "view", name = "fog" .. tostring(a.plain == 0 and "f" or "p") .. "_z" .. tostring(a.zoom or 15), zoom = api:getZoomF(), scale = api:getWorldScale(), cx = api:getCenterWorldX(), cy = api:getCenterWorldY(),
			w = ISWorldMap_instance.width, h = ISWorldMap_instance.height, origin = { api:worldOriginX(), api:worldOriginY() },
			pts = { { px, py, api:worldToUIX(px, py), api:worldToUIY(px, py) } } })
		return "shot:fog" .. tostring(a.plain == 0 and "f" or "p") .. "_z" .. tostring(a.zoom or 15)
	end
	steps[#steps + 1] = function() ISWorldMap_instance:close() end
	steps[#steps + 1] = 10
	return steps
end

EXP.minimap = function(a)
	local steps = {}
	local px, py = a.x or 10640, a.y or 9400
	steps[#steps + 1] = function()
		local mm = getPlayerMiniMap(0)
		if not mm then emit({ kind = "error", msg = "no minimap (sandbox Map.AllowMiniMap)" }) return end
		local p = player()
		p:setGodMod(true) p:setNoClip(true)
		p:setX(px + 0.5) p:setY(py + 0.5) p:setLastX(px + 0.5) p:setLastY(py + 0.5)
		WorldMapVisited.getInstance():setVisitedInSquares(px - 200, py - 200, px + 200, py + 200)
	end
	steps[#steps + 1] = 60
	for _, z in ipairs(numbers(a.zooms or "19,17,15,12")) do
		steps[#steps + 1] = function()
			local mm = getPlayerMiniMap(0)
			mm.inner.mapAPI:setZoom(z)
			mm.inner.mapAPI:setBoolean("Isometric", a.iso ~= 0)
		end
		steps[#steps + 1] = 60
		steps[#steps + 1] = function()
			local mm = getPlayerMiniMap(0)
			local api = mm.inner.mapAPI
			local name = "mini_z" .. tostring(z) .. (a.iso ~= 0 and "_iso" or "_flat")
			emit({ kind = "view", name = name, zoom = api:getZoomF(), scale = api:getWorldScale(), cx = api:getCenterWorldX(), cy = api:getCenterWorldY(),
				outer = { mm:getAbsoluteX(), mm:getAbsoluteY(), mm:getWidth(), mm:getHeight() },
				inner = { mm.inner:getAbsoluteX(), mm.inner:getAbsoluteY(), mm.inner:getWidth(), mm.inner:getHeight() },
				player = { player():getX(), player():getY() },
				pts = { { px, py, api:worldToUIX(px, py), api:worldToUIY(px, py) } }, screen = { getCore():getScreenWidth(), getCore():getScreenHeight() },
				options = optionRows(api) })
			return "shot:" .. name
		end
	end
	return steps
end

-- trace: counts the calls the stock Lua makes on the map objects while the stock screens run. Every method of the metatables of the map classes is wrapped
-- by a counter (the metatables are shared by all objects of a class), then the world map is opened, left running and closed, and the minimap runs.
local COUNTS = {}
local function wrapClass(obj, label)
	local mt = getmetatable(obj)
	if type(mt) ~= "table" then return false end
	local idx = mt.__index
	if type(idx) ~= "table" or idx.__pzrWrapped then return idx ~= nil end
	local names = {}
	for k, v in pairs(idx) do if type(v) == "function" then names[#names + 1] = k end end
	for _, k in ipairs(names) do
		local f = idx[k]
		local key = label .. "." .. k
		idx[k] = function(...)
			COUNTS[key] = (COUNTS[key] or 0) + 1
			return f(...)
		end
	end
	idx.__pzrWrapped = true
	return true
end

local function takeCounts(phase, frames)
	local copy = {}
	for k, v in pairs(COUNTS) do copy[k] = v end
	COUNTS = {}
	emit({ kind = "trace", phase = phase, frames = frames, counts = copy })
end

EXP.trace = function(a)
	local pane
	local startFrame
	return {
		function()
			pane = newPane(0, 0, 1280, 720, "world", false)
			local api = pane.mapAPI
			local wrapped = {}
			local function w(obj, label) local ok, r = pcall(wrapClass, obj, label) wrapped[#wrapped + 1] = label .. "=" .. tostring(ok and r) end
			w(pane.javaObject, "UIWorldMap") w(api, "V3")
			local style = api:getStyleAPI()
			w(style, "Style")
			for i = 1, style:getLayerCount() do
				local l = style:getLayerByIndex(i - 1)
				w(l, "Layer" .. l:getTypeString())
			end
			local sy = api:getSymbolsAPIv2()
			w(sy, "Symbols")
			local t = sy:addUntranslatedText("tmp", "text-note", 1, 1) w(t, "TextSymbol")
			local x = sy:addTexture("Skull", 1, 1) w(x, "TextureSymbol")
			sy:removeSymbol(t) sy:removeSymbol(x)
			w(api:getStreetsAPI(), "Streets")
			local mk = api:getMarkersAPI() w(mk, "Markers")
			local m1 = mk:addGridSquareMarker(1, 1, 1, 1, 1, 1, 1) w(m1, "Marker") mk:removeMarker(m1)
			w(WorldMapVisited.getInstance(), "Visited")
			w(WorldMapSettings.getInstance(), "Settings")
			emit({ kind = "trace", phase = "wrapped", wrapped = wrapped })
			COUNTS = {}
		end, 3,
		function() closePanes() COUNTS = {} end, 5,
		function() ISWorldMap.ShowWorldMap(0, nil, nil, nil) startFrame = frame end, 150,
		function() takeCounts("worldmap_open", frame - startFrame) startFrame = frame end, 120,
		function() takeCounts("worldmap_idle", frame - startFrame) ISWorldMap_instance.mapAPI:zoomAt(640, 360, -2) startFrame = frame end, 60,
		function() takeCounts("worldmap_zoom", frame - startFrame) ISWorldMap_instance:close() startFrame = frame end, 5,
		function() takeCounts("worldmap_close", frame - startFrame) startFrame = frame end, 120,
		function() takeCounts("minimap_idle", frame - startFrame) end,
	}
end

-- ---------------------------------------------------------------- driver
local screenSeen = {}
local SCREEN_PRESS_FIRST, SCREEN_PRESS_REPEAT = 60, 300
local function creationScreens()
	local main = MainScreen and MainScreen.instance
	return { spawn = MapSpawnSelect and MapSpawnSelect.instance, occupation = main and main.charCreationProfession, appearance = main and main.charCreationMain }
end
local function advanceCreationScreens()
	if inGame then return end
	for name, screen in pairs(creationScreens()) do
		if screen and screen.getIsVisible and screen:getIsVisible() then
			screenSeen[name] = screenSeen[name] or frame
			if (frame - screenSeen[name]) % SCREEN_PRESS_REPEAT == SCREEN_PRESS_FIRST then
				say(name .. " screen: pressing NEXT")
				screen:onOptionMouseDown({ internal = "NEXT" })
			end
		else
			screenSeen[name] = nil
		end
	end
end

local function loadQueue()
	local lines = readLines(CMDS)
	if not lines then return false end
	for _, l in ipairs(lines) do
		local f = split(l, "|")
		if f[1] == "run" and f[2] then queue[#queue + 1] = { name = f[2], args = parseArgs(f[3]) } end
	end
	return true
end

local function onRender()
	frame = frame + 1
	if frame % 300 == 0 then say("heartbeat state=" .. state .. " inGame=" .. tostring(inGame)) end
	advanceCreationScreens()
	if state == "boot" then
		if not inGame or frame - gameStartFrame < 300 or not player() then return end
		if not loadQueue() then say("no command file") state = "done" return end
		local p = player()
		pcall(function() p:setGodMod(true) p:setNoClip(true) p:setGhostMode(true) p:setInvisible(true) end)
		pcall(function() getCore():setShowYourUsername(false) end)
		emit({ kind = "world", player = { p:getX(), p:getY(), p:getZ() }, screen = { getCore():getScreenWidth(), getCore():getScreenHeight() }, mini = getPlayerMiniMap(0) ~= nil })
		state = "idle"
		return
	end
	if state == "idle" then
		if current then stepExperiment() return end
		local nextRun = table.remove(queue, 1)
		if not nextRun then emit({ kind = "end" }) state = "done" return end
		startExperiment(nextRun.name, nextRun.args)
	end
end

Events.OnRenderTick.Add(function()
	local ok, err = pcall(onRender)
	if not ok then
		say("error: " .. tostring(err))
		emit({ kind = "error", msg = tostring(err) })
	end
end)
Events.OnGameStart.Add(function() inGame = true gameStartFrame = frame say("OnGameStart") end)
say("loaded")
