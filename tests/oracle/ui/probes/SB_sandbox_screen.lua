-- context: menu
-- The sandbox screen of the custom sandbox path in the stock client: its preset list, pages and controls, and pictures of its first page. Rows: sb_screen.
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function press(screen)
	if screen and screen.getIsVisible and screen:getIsVisible() then screen:onOptionMouseDown({ internal = "NEXT" }) return true end
end
P.wait(60)
local solo = MainScreen.instance.soloScreen
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
solo:setVisible(true)
P.wait(30)
local panel = solo.panels[5]
P.mouse(panel:getAbsoluteX() + 100, panel:getAbsoluteY() + 100)
P.wait(10)
P.click(1)
P.wait(20)
solo:clickPlay()
P.wait(60)
press(MapSpawnSelect.instance)
P.wait(90)
local sc = MainScreen.instance.sandOptions
P.shot("sandbox_page1")
local n = 0 for _ in pairs(sc.controls) do n = n + 1 end
local opts = {}
for i, o in ipairs(sc.presetList.options or {}) do opts[#opts + 1] = S(o.text) end
local pr = {}
for k, v in pairs(sc.presets or {}) do pr[#pr + 1] = S(k) .. "=" .. S(type(v) == "table" and (v.name or v.text or "t") or v) end
table.sort(pr)
local pages = {}
for i, it in ipairs(sc.listbox.items) do pages[#pages + 1] = S(it.text) end
P.emit("sb_screen", { controls = n, presetOptions = table.concat(opts, "|"), presetSelected = S(sc.presetList.selected), presets = table.concat(pr, "|"), pages = table.concat(pages, "|"),
	saveBtn = S(sc.savePresetButton and sc.savePresetButton.title), delBtn = S(sc.deletePresetButton and sc.deletePresetButton.title), playBtn = S(sc.playButton and sc.playButton.title) })
local vals = {}
for _, name in ipairs({ "Zombies", "DayLength", "StartMonth", "StartDay", "StartTime", "WaterShut", "ElecShut", "Rain", "Distribution", "VehicleStoryChance", "Alarm" }) do
	local c = sc.controls[name]
	vals[#vals + 1] = name .. "=" .. S(c and c.selected) .. "/" .. S(c and c.options and #c.options)
end
P.emit("sb_screen", { values = table.concat(vals, ";") })
-- the second page and the preset change
sc.listbox.selected = 2
sc:onMouseDownListbox(sc.listbox.items[2].item)
P.wait(30)
P.shot("sandbox_page2")
P.done()
