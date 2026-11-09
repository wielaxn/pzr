-- Camera trace library for the motion client mod (tools/oracle/client_motion.py): load with Pz.lib("camlib.lua").
-- It writes one "cam" line per event that fires inside a frame, so the order of the events inside one frame and the camera numbers at each
-- of them are measured, not assumed. Public Lua API only (global functions, the IsoCamera class, the Core object).
--   C = Pz.lib("camlib.lua")
--   C.on("tag")      start writing lines under the tag (every tick, player update, render tick and post-render event)
--   C.off()          stop
--   C.snap(src)      one line now
local M = {}
local active, tag, seq = false, nil, 0

local function num(f, ...)
	local ok, v = pcall(f, ...)
	if ok and type(v) == "number" then return v end
	return nil
end

-- the camera numbers the Lua API can read for player 0, and the player's own numbers
function M.snap(src)
	local p = getPlayer()
	if not p then return nil end
	local core = getCore()
	seq = seq + 1
	local s = {
		kind = "cam", tag = tag, src = src, seq = seq, n = Pz.n(), ms = getTimestampMs(),
		px = p:getX(), py = p:getY(), pz = p:getZ(),
		ox = num(getCameraOffX), oy = num(getCameraOffY),
		tx = num(IsoCamera.getTOffX), ty = num(IsoCamera.getTOffY),
		lx = num(IsoCamera.getLastOffX), ly = num(IsoCamera.getLastOffY),
		rx = num(IsoCamera.getRightClickOffX), ry = num(IsoCamera.getRightClickOffY),
		zoom = num(core.getZoom, core, 0), tz = num(core.getNextZoom, core, 0, 0),
		tf = num(function() return getGameTime():getThirtyFPSMultiplier() end),
		mult = num(function() return getGameTime():getMultiplier() end),
		tm = num(function() return getGameTime():getTrueMultiplier() end),
		speed = num(function() return UIManager.getSpeedControls():getCurrentGameSpeed() end),
		auto = num(function() return core:getAutoZoom(0) and 1 or 0 end),
		mx = num(getMouseX), my = num(getMouseY),
		aim = num(function() return p:isAiming() and 1 or 0 end),
		vkm = num(function() return p:getVehicle():getCurrentSpeedKmHour() end),
		vx = num(function() return p:getVehicle():getX() end), vy = num(function() return p:getVehicle():getY() end),
		oy_chr = num(function() return p:getOffsetY() end),
	}
	return s
end

local function emit(src)
	if not active then return end
	local s = M.snap(src)
	if s then Pz.log(s) end
end

function M.on(t) tag = t active = true end
function M.off() active = false end
function M.emit(src) emit(src) end

-- bring the zoom to a level of the list and wait until it has arrived (update-driven scripts)
function M.goto_zoom(z)
	local core = getCore()
	for _ = 1, 20 do
		local cur = core:getNextZoom(0, 0)
		if math.abs(cur - z) < 0.001 then break end
		core:doZoomScroll(0, cur < z and 1 or -1)
		Pz.wait(2)
	end
	local n0 = Pz.n()
	while Pz.n() - n0 < 1200 and core:getZoom(0) ~= core:getNextZoom(0, 0) do Pz.wait(1) end
	Pz.wait(30)
end

-- Threads driven by the render event instead of the update event, for the stretches where the game is paused and no update event fires.
local rthreads = {}
function M.rspawn(fn) rthreads[#rthreads + 1] = coroutine.create(fn) end
function M.rwait(n) for _ = 1, n do coroutine.yield() end end
local function runRenderThreads()
	local keep = {}
	for _, co in ipairs(rthreads) do
		local ok, err = coroutine.resume(co)
		if not ok then Pz.log({ ev = "rthread_error", message = tostring(err) })
		elseif coroutine.status(co) ~= "dead" then keep[#keep + 1] = co end
	end
	rthreads = keep
end
function M.rthreadsAlive() return #rthreads end

if not M.hooked then
	M.hooked = true
	Events.OnTick.Add(function() emit("tick") end)
	Events.OnPlayerUpdate.Add(function() emit("pupd") end)
	Events.OnRenderTick.Add(function() emit("render") runRenderThreads() end)
	if Events.OnPostRender then Events.OnPostRender.Add(function() emit("post") end) end
end
return M
