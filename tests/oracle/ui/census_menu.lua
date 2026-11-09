-- context: menu
-- Call census, main menu part: idle, hover over the menu buttons, the options screen with each of its pages.
local main = MainScreen.instance
local function center(el) return el:getAbsoluteX() + el:getWidth() / 2, el:getAbsoluteY() + el:getHeight() / 2 end

P.phase("menu_idle")
P.waitMs(8000)

P.trace("menu_frame", 8000)
P.wait(2)
P.traceStop()

P.phase("menu_hover")
for _, name in ipairs({ "survivalOption", "optionsOption", "modsOption", "creditOption", "exitOption" }) do
	local b = main[name]
	if b and b:isVisible() then
		local x, y = center(b)
		P.mouse(x, y)
		P.waitMs(800)
	end
end

P.phase("options_open")
if main.optionsOption then
	local x, y = center(main.optionsOption)
	P.mouse(x, y)
	P.waitMs(300)
	P.click(1)
end
P.waitMs(2000)
local mo = main.mainOptions
local tabs = mo and mo.tabs
local count = 0
if tabs and tabs.viewList then
	count = #tabs.viewList
	for i = 1, count do
		P.phase("options_page_" .. i)
		tabs:activateViewById(i)
		P.waitMs(3000)
	end
end
P.emit("options_pages", { count = count })

P.phase("options_close")
if mo and mo.backButton then
	local x, y = center(mo.backButton)
	P.mouse(x, y)
	P.waitMs(300)
	P.click(1)
end
P.waitMs(2000)
P.phase("menu_after_options")
P.waitMs(2000)
