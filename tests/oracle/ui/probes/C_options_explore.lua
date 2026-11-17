-- context: menu
local function click(x, y)
	P.mouse(x, y + 1); P.wait(3)
	P.click(1); P.wait(3)
end
P.wait(180)
click(160, 523)
P.wait(40)
local ctl
for _, o in ipairs(MainOptions.instance.gameOptions.options) do if o.name == "vsync" then ctl = o.control end end
P.emit("n0", { n = UIManager.getUI():size() })
click(703, 244)
P.wait(5)
P.emit("n1", { n = UIManager.getUI():size() })
click(712, 633)
P.wait(10)
local ui = UIManager.getUI()
P.emit("n2", { n = ui:size() })
for i = 0, ui:size() - 1 do
	local e = ui:get(i)
	local ok, t = pcall(function() return e:getTable() end)
	local ty = ok and t and t.Type or "?"
	local ok2, s = pcall(function() return tostring(e) end)
	local tx = ""
	if ok and t then tx = tostring(t.text or t.title or t.name or "") end
	P.emit("el", { i = i, ty = tostring(ty), s = ok2 and s or "?", tx = tx })
end
local dlg = ui:get(2):getTable()
local ks = {}
for k, v in pairs(dlg) do local t = type(v) ks[#ks+1] = tostring(k) .. ":" .. t .. ((t=="number" or t=="string" or t=="boolean") and ("=" .. tostring(v)) or "") end
table.sort(ks)
P.emit("dlgkeys", ks)
local btn = {}
for k, c in pairs(dlg.children) do
	if type(c) == "table" and c.isButton then btn[#btn+1] = { k = k, title = c.title, x = c:getAbsoluteX(), y = c:getAbsoluteY(), w = c.width, h = c.height } end
end
P.emit("buttons", btn)
