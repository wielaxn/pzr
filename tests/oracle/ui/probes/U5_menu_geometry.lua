-- context: menu
-- Interface step U5 (the window resize): the position and size of every element of the interface at the main menu and with the options screen open, in window pixels, with the screen size the
-- core reports. Run at two window sizes, it gives the layout the shipped Lua makes at each size; the engine's own run resizes its window from the first size to the second and is compared with it.
local MAX_DEPTH = 6
local function describe(element, depth, rows)
	local t = element:getTable()
	local name = (t ~= nil and t.Type ~= nil) and tostring(t.Type) or "?"
	rows[#rows + 1] = depth .. ":" .. name .. (element:isVisible() and "" or "(hidden)") .. "@" .. element:getAbsoluteX() .. "," .. element:getAbsoluteY() .. "," .. element:getWidth() .. "," .. element:getHeight()
	if depth < MAX_DEPTH then
		local children = element:getControls()
		for i = 0, (children ~= nil and children:size() or 0) - 1 do describe(children:get(i), depth + 1, rows) end
	end
end
local function geometry(tag)
	local rows = {}
	local roots = UIManager.getUI()
	for i = 0, roots:size() - 1 do describe(roots:get(i), 0, rows) end
	local core = getCore()
	for start = 1, #rows, 200 do
		local chunk = {}
		for i = start, math.min(start + 199, #rows) do chunk[#chunk + 1] = rows[i] end
		P.emit(tag, { screen = core:getScreenWidth() .. "x" .. core:getScreenHeight(), start = start, rows = chunk })
	end
end
P.wait(180)
geometry("menu_geometry")
-- a probe given `RESIZE_TO` in the first line of its folder's `pzr_u5_resize.txt` is not needed: the second part of the run changes the window size the way the options screen does
local resizeTo = nil
local reader = getFileReader("pzr_u5_resize.txt", false)
if reader then resizeTo = reader:readLine() reader:close() end
if resizeTo then
	getCore():setResolution(resizeTo)
	P.wait(120)
	geometry("resized_geometry")
end
P.mouse(160, 524); P.wait(3); P.click(1); P.wait(3)    -- OPTIONS
P.wait(40)
geometry("options_geometry")
