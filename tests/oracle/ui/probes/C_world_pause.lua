-- context: world
-- Spec: spec/ui/boot-and-flow.md B7 step 7, B21, and spec/ui/events.md (OnTickEvenPaused with 0.0 while paused). Pause by game speed 0, then restore speed 1.
local counts = { OnTick = 0, OnTickEvenPaused = 0, OnPlayerUpdate = 0, OnPreUIDraw = 0, EveryOneMinute = 0 }
local args = {}
for n, _ in pairs(counts) do
	Events[n].Add(function(a)
		counts[n] = counts[n] + 1
		if n == "OnTickEvenPaused" and #args < 5 then args[#args + 1] = tostring(a) end
	end)
end
local function snap() local t = {} for k, v in pairs(counts) do t[k] = v end return t end
local function delta(a, b) local t = {} for k, v in pairs(b) do t[k] = v - a[k] end return t end
local ok = pcall(setGameSpeed, 0)
P.wait(5)
local a = snap()
local t = getGameTime():getTimeOfDay()
P.wait(60)
local b = snap()
P.emit("paused", { set_ok = ok, paused = isGamePaused(), speed = getGameSpeed(), delta60 = delta(a, b), first_args = args, clock_moved = getGameTime():getTimeOfDay() ~= t })
pcall(setGameSpeed, 1)
P.wait(5)
local c = snap()
P.wait(60)
P.emit("running", { paused = isGamePaused(), speed = getGameSpeed(), delta60 = delta(c, snap()) })
local mult = {}
for _, s in ipairs({ 2, 3, 4, 1 }) do
	pcall(setGameSpeed, s)
	P.wait(3)
	mult[#mult + 1] = { s, getGameSpeed(), getGameTime():getTrueMultiplier() }
end
P.emit("speeds", mult)
