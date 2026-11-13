-- context: menu
-- Observation scenario for the video sound question (run by tests/oracle/audio/video_audio_probe.py): the title screen background plays, then the Play entry
-- opens the new game screens whose game mode previews are videos with an audio stream. Marks (probe rows named `mark`) give the wall-clock time of each step.
local main = MainScreen.instance
local function mark(name) P.emit("mark", { name = name }) end
local function center(el) return el:getAbsoluteX() + el:getWidth() / 2, el:getAbsoluteY() + el:getHeight() / 2 end
local function step(name, action, wait)
	mark(name .. "_start")
	action()
	P.waitMs(wait)
	mark(name .. "_end")
end
step("title_idle", function() end, 10000)
step("click_play", function()
	local b = main.survivalOption
	if b then local x, y = center(b) P.mouse(x, y + 1) P.waitMs(300) P.click(1) end
end, 12000)
P.shot("play_screen")
step("pick_other_mode", function()
	local s = main.soloScreen
	if s and s.panels and s.panels[2] then s:onItemClick(s.panels[2], 0, 0) end
end, 10000)
P.shot("other_mode")
step("back_to_title", function() P.key("esc") end, 6000)
mark("scenario_end")
