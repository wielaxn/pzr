-- context: world
-- Spec: spec/ui/boot-and-flow.md B7, B21, B22. Order of the per-frame events inside the first frames after the world started, and the arguments of
-- OnTick / OnTickEvenPaused (expected: the same running count n in one update, OnTickEvenPaused(n) before OnTick(n)).
local names = { "OnTickEvenPaused", "OnPlayerUpdate", "OnTick", "OnPostRender", "OnPreUIDraw", "OnPostUIDraw", "OnRenderTick", "OnZombieUpdate", "OnPlayerMove", "OnSleepingTick" }
local seq, counts = {}, {}
local recording = true
for _, n in ipairs(names) do counts[n] = 0 end
for _, n in ipairs(names) do
	Events[n].Add(function(a, b)
		counts[n] = counts[n] + 1
		if recording and #seq < 80 then
			local arg = a
			if type(a) ~= "number" and type(a) ~= "string" then arg = type(a) end
			seq[#seq + 1] = { n, P.frame(), arg }
		end
	end)
end
P.wait(8)
recording = false
local c0, f0, t0 = {}, P.frame(), P.ms()
for _, n in ipairs(names) do c0[n] = counts[n] end
P.wait(300)
local f1, t1 = P.frame(), P.ms()
local diff = {}
for _, n in ipairs(names) do diff[n] = counts[n] - c0[n] end
P.emit("world_frame_order", { seq = seq, per300 = diff, frames = f1 - f0, ms = t1 - t0 })
