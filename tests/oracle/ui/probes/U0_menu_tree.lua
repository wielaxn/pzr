-- context: menu
-- Interface step U0 (harness ui_boot_main_menu): the interface tree of the main menu. Lists the root list of the interface manager and, for each
-- element, its children (depth first, at most 6 levels): the name of its Lua table (`Type`), the class of its engine element, the number of
-- children, whether it is visible. Also the number of elements counted and whether `MainScreen.instance` exists.
local MAX_DEPTH = 6
local rows = {}
local function name_of(element)
	local t = element:getTable()
	if t ~= nil and t.Type ~= nil then return tostring(t.Type) end
	return "?"
end
local function walk(element, depth)
	local children = element:getControls()
	local n = children ~= nil and children:size() or 0
	rows[#rows + 1] = { depth = depth, name = name_of(element), children = n, visible = element:isVisible() }
	if depth < MAX_DEPTH then
		for i = 0, n - 1 do walk(children:get(i), depth + 1) end
	end
end
local roots = UIManager.getUI()
for i = 0, roots:size() - 1 do walk(roots:get(i), 0) end
P.emit("tree", { roots = roots:size(), elements = #rows, main_screen = MainScreen ~= nil and MainScreen.instance ~= nil })
for start = 1, #rows, 200 do
	local chunk = {}
	for i = start, math.min(start + 199, #rows) do chunk[#chunk + 1] = rows[i] end
	P.emit("tree_rows", { rows = chunk })
end
