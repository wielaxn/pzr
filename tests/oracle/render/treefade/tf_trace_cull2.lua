-- Tree fade, the draw margins, second run (one tree at a time on the screen-horizontal and screen-vertical lines, player offsets, a pan held until it is steady)
-- Tree fade, the draw margins (spec/render/tree-fade.md TF2): which tree objects the game draws at all, read from the tree's own crown value.
-- A tree object made new has crown value 0 and only a tree that is drawn moves it up (TF11), so after 45 frames the crown value says whether
-- the tree was drawn, with no flag, no box and no black squares in the way. Trees of one kind stand on the player's row (east and west) and on
-- its diagonal (south and north) at growing distances; the window is the game's own, the camera still or panned by the aim key with the mouse at
-- the left or the right edge. The window size and the camera's offsets are logged with every series.
-- Needs -debug:
--   python3 tools/oracle/client_motion.py --accept-tos --debug --label tfcull --script tests/oracle/render/treefade/tf_trace_cull2.lua
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local C = M.CENTRE
local SPR = { ord = "e_americanholly_1_2", xl = "e_redmapleJUMBOXL_1_0", xxl = "e_redmapleJUMBOXXL_1_0" }

local cache = {}
local function field(obj, name)
	local key = tostring(obj:getClass()) .. "/" .. name
	if cache[key] == nil then
		cache[key] = false
		for i = 0, getNumClassFields(obj) - 1 do
			local f = getClassField(obj, i)
			if tostring(f):find("%." .. name .. "$") then cache[key] = f break end
		end
	end
	if not cache[key] then return nil end
	return getClassFieldVal(obj, cache[key])
end
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return nil end

local tracked, order = {}, {}
local function mk(name, kind, x, y)
	local sq = getCell():getGridSquare(x, y, 0)
	if not sq then Pz.log({ ev = "no_square", name = name, x = x, y = y }) return nil end
	local obj = IsoTree.new(sq, SPR[kind])
	sq:AddTileObject(obj)
	tracked[name] = { obj = obj, x = x, y = y }
	order[#order + 1] = name
	return obj
end
local function dropAll()
	for _, n in ipairs(order) do
		local t = tracked[n]
		pcall(function() t.obj:getSquare():RemoveTileObject(t.obj) end)
	end
	tracked, order = {}, {}
end

local core = getCore()
local function camera()
	return {
		w = core:getScreenWidth(), h = core:getScreenHeight(), zoom = core:getZoom(0),
		offx = try(function() return IsoCamera.getOffX() end), offy = try(function() return IsoCamera.getOffY() end),
		rcx = try(function() return IsoCamera.getRightClickOffX() end), rcy = try(function() return IsoCamera.getRightClickOffY() end),
		px = p:getX(), py = p:getY(),
	}
end

local function read(tag, kind, pan)
	local rows = {}
	for _, name in ipairs(order) do
		local t = tracked[name]
		rows[#rows + 1] = { name, t.x, t.y, field(t.obj, "cutawayAlpha"), field(t.obj, "fadeAlpha"), field(t.obj, "renderFlag") and 1 or 0 }
	end
	Pz.log({ kind = "cull", tag = tag, tree = kind, pan = pan, cam = camera(), rows = rows })
end

local FX, FY = math.floor(C.x), math.floor(C.y)

-- One tree at a time at each place of `places` ({name, dx, dy} from the player's square): made new, read after 12 frames (a tree that is drawn has
-- crown value 0.27 by then, one that is not has 0), then removed. One at a time, so no tree stands in the way of another's sight.
local function series(tag, kind, places, extra)
	local rows = {}
	for _, pl in ipairs(places) do
		local x, y = math.floor(p:getX()) + pl[2], math.floor(p:getY()) + pl[3]
		local obj = mk(pl[1], kind, x, y)
		if obj then
			Pz.wait(12)
			rows[#rows + 1] = { pl[1], x, y, field(obj, "cutawayAlpha"), field(obj, "renderFlag") and 1 or 0 }
		end
		dropAll()
	end
	Pz.log({ kind = "cull2", tag = tag, extra = extra, cam = camera(), rows = rows })
end

-- The screen-horizontal line: (a, -a) has u = 128 a, v = 0 of the player's row; (a + 1, -a) has u = 128 a + 64, v = 32.
local function horizontal(from, to)
	local out = {}
	for j = from, to do
		local a = j >= 0 and math.floor(j / 2) or -math.floor(-j / 2)
		if j % 2 == 0 then out[#out + 1] = { "h" .. j, a, -a } else out[#out + 1] = { "h" .. j, a + 1, -a } end
	end
	return out
end
-- The screen-vertical line: (n, n) has u = 0, v = 32 2 n (from the player's square).
local function vertical(from, to)
	local out = {}
	for n = from, to do out[#out + 1] = { "v" .. n, n, n } end
	return out
end

-- A: the camera still, the player at four places inside its square and then moved 3 squares: does the cut move with the player (a margin) or
-- stay at a chunk boundary?
Pz.mouse(640, 360)
for _, off in ipairs({ { 0.5, 0.5 }, { 0.75, 0.5 }, { 0.25, 0.5 }, { 0.99, 0.5 } }) do
	Pz.tpHold(FX + off[1], FY + off[2], 0, 40)
	Pz.wait(30)
	series("A_still_" .. off[1], "ord", horizontal(-24, 24), { px = off[1] })
end
for _, shift in ipairs({ 3, 5 }) do
	Pz.tpHold(FX + shift + 0.5, FY + 0.5, 0, 40)
	Pz.wait(30)
	series("A_moved_" .. shift, "ord", horizontal(-24, 24), { shift = shift })
	series("A_movedv_" .. shift, "ord", vertical(-14, 24), { shift = shift })
end
Pz.tpHold(FX + 0.5, FY + 0.5, 0, 40)
Pz.wait(30)
series("A_vertical", "ord", vertical(-14, 24), {})

-- B: panned, the aim key held 400 frames before the trees are made so that the pan is steady; mouse at the right, left, top and bottom
for _, pan in ipairs({ { "right", 1180, 360 }, { "left", 100, 360 }, { "up", 640, 40 }, { "down", 640, 690 } }) do
	Pz.key("ctrl", false)
	Pz.mouse(pan[2], pan[3])
	Pz.wait(20)
	Pz.key("ctrl", true)
	Pz.wait(400)
	series("B_" .. pan[1] .. "_h", "ord", horizontal(-24, 24), { pan = pan[1], steady = true })
	series("B_" .. pan[1] .. "_v", "ord", vertical(-14, 24), { pan = pan[1], steady = true })
end
Pz.key("ctrl", false)
Pz.mouse(640, 360)
Pz.wait(30)
Pz.done()
