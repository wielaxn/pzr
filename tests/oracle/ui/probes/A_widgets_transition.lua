-- context: menu
-- Rule W14: UITransition fractions per update, direction switches, completion after a long gap.
local function run(tag, t, n)
	local rows = {}
	for i = 1, n do
		P.wait(1); t:update()
		rows[#rows + 1] = getTimestampMs() % 100000 .. ":" .. string.format("%.3f", t:fraction()) .. "/" .. string.format("%.1f", t:getElapsed())
	end
	P.emit(tag, rows)
end
local t = UITransition.new()
P.emit("defaults", { fraction = t:fraction(), elapsed = t:getElapsed() })
t:init(300, false)
run("fade_in_300ms", t, 25)
t:setFadeIn(false)    -- starts a 200 ms fade-out
run("set_fade_in_false", t, 20)
t:setFadeIn(true)     -- starts a 100 ms fade-in
run("set_fade_in_true", t, 12)
P.wait(60)            -- long gap without update
t:update()
P.emit("after_gap", { elapsed = t:getElapsed(), fraction = t:fraction() })
t:reset()
t:setIgnoreUpdateTime(true)
P.wait(60); t:update()
P.emit("after_gap_ignore", { elapsed = t:getElapsed() })
