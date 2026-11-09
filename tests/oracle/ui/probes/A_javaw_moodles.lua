-- context: world
-- Rule V6: MoodlesUI panels per slot, getInstance, wiggle calls (no errors), panel placement.
P.wait(40)
local pl = getPlayer()
local rows = {}
for i = 0, 3 do
	local m = UIManager.getMoodleUI(i)
	rows[#rows + 1] = i .. ":" .. (m and (m:getX() .. "," .. m:getY() .. "," .. m:getWidth() .. "," .. m:getHeight() .. ",vis=" .. tostring(m:isVisible())) or "nil")
end
P.emit("panels", rows)
local inst = MoodlesUI.getInstance()
P.emit("instance", { isSlot0 = tostring(inst == UIManager.getMoodleUI(0)), isSlot3 = tostring(inst == UIManager.getMoodleUI(3)) })
MoodlesUI.wiggle(pl, MoodleType.PANIC)
MoodlesUI.wiggle(pl, MoodleType.TIRED)
P.wait(3)
P.emit("after_wiggle", { sizeOption = getCore():getOptionMoodleSize(), width = UIManager.getMoodleUI(0):getWidth() })
