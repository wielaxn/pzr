-- context: menu
-- Spec: spec/ui/options.md; docs/parity/options-audit.md. Opens the options screen with the OPTIONS button and, for each of its tabs, writes one row per element of
-- the screen's tree: the class name, the text of the label or title, the place, every plain field (numbers, booleans, short texts) and the lists a choice box or a
-- tick box holds. The same probe runs on the stock client (tools/oracle/ui_oracle.py) and on ours (the example `ui_input_probe`), so the two trees can be diffed.
local function click(x, y)
	P.mouse(x, y + 1); P.wait(3)
	P.click(1); P.wait(3)
end

local SKIP = { parent = true, children = true, javaObject = true, target = true, tooltipUI = true, joyfocus = true, drawJoypadFocus = true }

local function plain(value)
	local kind = type(value)
	if kind == "number" or kind == "boolean" then return value end
	if kind == "string" and #value <= 120 then return value end
	return nil
end

local function listOf(value)
	if type(value) ~= "table" then return nil end
	local out = {}
	local count = 0
	for key, item in pairs(value) do
		count = count + 1
		if count > 80 then break end
		local entry = plain(item)
		if entry == nil and type(item) == "table" then
			entry = {}
			for k, v in pairs(item) do
				local p = plain(v)
				if p ~= nil then entry[tostring(k)] = p end
			end
		end
		out[tostring(key)] = entry
	end
	return out
end

-- The text of the label to the left of a control on the same row (the nearest one), the name an option has on the screen.
local function labelOf(element)
	local parent = element.parent
	if type(parent) ~= "table" or type(parent.children) ~= "table" then return nil end
	local best
	for _, other in pairs(parent.children) do
		if type(other) == "table" and other ~= element and type(other.name) == "string" and not other.isCombobox and not other.isTickBox
			and not other.isButton and not other.isSlider and not other.isSliderPanel
			and type(other.x) == "number" and type(other.y) == "number" and type(element.x) == "number" and type(element.y) == "number" then
			if math.abs(other.y - element.y) < 6 and other.x < element.x and (not best or other.x > best.x) then best = other end
		end
	end
	return best and best.name
end

local function describe(element, depth, path)
	local row = { depth = depth, path = path, label = labelOf(element), fields = {}, lists = {} }
	for key, value in pairs(element) do
		if not SKIP[key] then
			local p = plain(value)
			if p ~= nil then
				row.fields[tostring(key)] = p
			elseif type(value) == "table" and (key == "options" or key == "selected" or key == "choices" or key == "values") then
				row.lists[tostring(key)] = listOf(value)
			end
		end
	end
	return row
end

local function walk(element, depth, path, rows)
	rows[#rows + 1] = describe(element, depth, path)
	local children = element.children
	if type(children) ~= "table" then return end
	local ordered = {}
	for key, child in pairs(children) do
		if type(child) == "table" then ordered[#ordered + 1] = { key = key, child = child } end
	end
	table.sort(ordered, function(a, b) return tostring(a.key) < tostring(b.key) end)
	for _, item in ipairs(ordered) do
		walk(item.child, depth + 1, path .. "/" .. tostring(item.key), rows)
	end
end

local function dump(tag)
	local rows = {}
	local root = MainOptions and MainOptions.instance
	if root == nil then P.emit(tag, { missing = true }) return end
	walk(root, 0, "root", rows)
	local chunk = {}
	for i, row in ipairs(rows) do
		chunk[#chunk + 1] = row
		if #chunk == 40 or i == #rows then
			P.emit(tag, chunk)
			chunk = {}
		end
	end
end

P.wait(180)
click(160, 523)                      -- OPTIONS
P.wait(40)
dump("opt_tab1")
local tabs = { 461, 574, 671, 787, 903, 1015 }
for i, x in ipairs(tabs) do
	click(x, 115); P.wait(20)
	dump("opt_tab" .. (i + 1))
end
