-- context: menu
-- Spec: spec/ui/core-and-misc-api.md N1 to N17. Everything is a read except ActiveMods.getById("PzrC_list") (creates an empty list) and copyTable/mergeTable on local tables.
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR" end
local core, out = getCore(), {}
out.modes = { isClient = try(isClient), isServer = try(isServer), isMultiplayer = try(isMultiplayer), isDemo = try(isDemo), isDebugEnabled = try(isDebugEnabled), getDebug = try(getDebug),
	coreDebug = try(function() return core:getDebug() end), dedicated = try(function() return core:isDedicated() end) }
P.emit("core_modes", out.modes)
P.emit("core_platform", { steam = try(getSteamModeActive), deck = try(isSteamRunningOnSteamDeck), mac = try(isSystemMacOS), sep = try(getFileSeparator), stream = try(getStreamModeActive), quit_cooldown = try(isQuitCooldown) })
local zl = try(function() return core:getDefaultZoomLevels() end)
local levels = {}
if zl ~= "ERR" then for i = 0, zl:size() - 1 do levels[#levels + 1] = zl:get(i) end end
P.emit("core_misc", { zoom_levels = levels, bullet = try(function() return core:getBulletVersion() end), mic_indicator = try(function() return core:getMicVolumeIndicator() end),
	mic_error = try(function() return core:getMicVolumeError() end), server_voip = try(function() return core:getServerVOIPEnable() end), selected_map_before = tostring(try(function() return core:getSelectedMap() end)) })
try(function() core:setSelectedMap("PzrC_map") end)
P.emit("selected_map", { after = tostring(try(function() return core:getSelectedMap() end)) })
try(function() core:setSelectedMap(nil) end)
local perf = getPerformance()
local saved = try(function() return perf:getViewConeOpacity() end)
local clamp = {}
for _, v in ipairs({ -3, 0, 5, 9 }) do try(function() perf:setViewConeOpacity(v) end) clamp[#clamp + 1] = v .. "->" .. tostring(try(function() return perf:getViewConeOpacity() end)) end
try(function() perf:setViewConeOpacity(saved) end)
P.emit("perf", { fog = try(function() return perf:getFogQuality() end), water = try(function() return perf:getWaterQuality() end), puddles = try(function() return perf:getPuddlesQuality() end),
	lighting = try(function() return perf:getLightingFPS() end), ui = try(function() return perf:getUIRenderFPS() end), uncapped = try(function() return perf:isFramerateUncapped() end),
	cone_clamp = clamp, restored = try(function() return perf:getViewConeOpacity() end), sys_uncapped = try(function() return SystemDisabler.getUncappedFPS() end), sys_adv_sound = try(function() return SystemDisabler.getEnableAdvancedSoundOptions() end) })
-- sandbox
local sb = getSandboxOptions()
local sbout = { same = (sb == getSandboxOptions()), spam = try(function() return sb:isUnstableScriptNameSpam() end), clothes = try(function() return sb:getAllClothesUnlocked() end),
	apo = try(function() return sb:getTimeSinceApo() end), unknown = tostring(try(function() return sb:getOptionByName("PzrC_NoSuchOption") end)) }
local zo = try(function() return sb:getOptionByName("Zombies") end)
if zo ~= "ERR" and zo ~= nil then sbout.zombies = try(function() return zo:getValue() end) sbout.zombies_default = try(function() return zo:getDefaultValue() end) end
local lo = try(function() return sb:getOptionByName("LootItemRemovalList") end)
if lo ~= "ERR" and lo ~= nil then
	local keep = try(function() return lo:getValue() end)
	try(function() lo:setValue(" a , b,c ,, d") end)
	local set = try(function() return lo:getSplitCSVList() end)
	local items = {}
	if set ~= "ERR" then local it = set:iterator() while it:hasNext() do items[#items + 1] = "[" .. tostring(it:next()) .. "]" end end
	table.sort(items)
	sbout.csv = items
	try(function() lo:setValue(keep) end)
end
sbout.load_missing = try(function() return sb:loadGameFile("PzrC_NoSuchPreset") end)
local draws = {}
for _, m in ipairs({ 1, 2, 3, 5, 6, 7, 8, 9 }) do
	local lo_, hi_, lo2, hi2 = 1e12, -1e12, 1e12, -1e12
	for _ = 1, 400 do
		local w = try(function() return sb:randomWaterShut(m) end)
		local e = try(function() return sb:randomElectricityShut(m) end)
		if type(w) == "number" then lo_ = math.min(lo_, w) hi_ = math.max(hi_, w) end
		if type(e) == "number" then lo2 = math.min(lo2, e) hi2 = math.max(hi2, e) end
	end
	draws[#draws + 1] = { m, lo_, hi_, lo2, hi2 }
end
sbout.shut = draws
P.emit("sandbox_misc", sbout)
-- mods
local am = try(function() return ActiveMods.getById("default") end)
local cg = try(function() return ActiveMods.getById("currentGame") end)
local new = try(function() return ActiveMods.getById("PzrC_list") end)
local again = try(function() return ActiveMods.getById("pzrc_LIST ") end)
P.emit("active_mods", { default_n = am ~= "ERR" and am:getMods():size() or -1, current_n = cg ~= "ERR" and cg:getMods():size() or -1, new_empty = new ~= "ERR" and new:getMods():size() == 0,
	same_object = (new == again), blank = tostring(try(function() return ActiveMods.getById("  ") end)) })
-- maps
local mg = try(function() return MapGroups.new() end)
local mgo = {}
if mg ~= "ERR" and mg ~= nil then
	try(function() mg:createGroups() end)
	mgo.n = try(function() return mg:getNumberOfGroups() end)
	local dirs = try(function() return mg:getMapDirectoriesInGroup(0) end)
	local t = {}
	if dirs ~= "ERR" then for i = 0, dirs:size() - 1 do t[#t + 1] = dirs:get(i) end end
	mgo.group0 = t
	mgo.bad_index = tostring(try(function() return mg:getMapDirectoriesInGroup(99) end))
end
P.emit("map_groups", mgo)
local mi = try(function() return getMapInfo("Muldraugh, KY") end)
local lots = {}
if mi ~= "ERR" and mi ~= nil then for k, v in pairs(mi.lots or {}) do lots[#lots + 1] = tostring(k) .. "=" .. tostring(v) end end
local keys = {}
if mi ~= "ERR" and mi ~= nil then for k in pairs(mi) do keys[#keys + 1] = k end table.sort(keys) end
P.emit("map_info", { found = (mi ~= "ERR" and mi ~= nil), keys = keys, lots = lots, unknown = tostring(try(function() return getMapInfo("PzrC_NoMap") end)) })
P.emit("map_misc", { lots = (function() local l = try(getLotDirectories) if l == "ERR" or l == nil then return -1 end return l:size() end)(), online = (function() local l = try(getOnlinePlayers) if l == "ERR" or l == nil then return -1 end return l:size() end)(),
	sanitize = try(sanitizeWorldName, " a/b\\c?d*e<f>g:h|i j "), save_missing = try(checkSaveFolderExists, "PzrC_nothing"), file_ok = try(fileExists, "media/lua/shared/env.lua"), file_missing = try(fileExists, "media/PzrC_nothing.txt") })
-- helpers
local src = { 1, 2, { x = 1, y = { 3 } }, k = "v" }
local cp = copyTable(src)
local mt = mergeTable({ 1, 2 }, { 3 }, { nil, 5 }, { a = 1 })
P.emit("table_helpers", { deep = (cp[3] ~= src[3] and cp[3].y[1] == 3 and cp[3].y ~= src[3].y), key = cp.k, merged = mt, merged_n = #mt,
	to_filled = (function() local to = { zz = 1 } copyTable(to, { a = 2 }) return { to.zz == nil, to.a } end)() })
local o = try(function() return core end)
P.emit("types", { t_table = typeof({}), t_tab_type = typeof({ Type = "Foo" }), t_num = typeof(1), t_nil = typeof(nil), t_str = typeof("s"), t_core = typeof(core), t_fn = typeof(print),
	inst_core = instanceof(core, "Core"), inst_nil = instanceof(nil, "Core"), inst_unknown = instanceof(core, "NoSuchClassPzrC"), inst_closure = instanceof(function() end, "LuaClosure"),
	is_table = isTable({}), is_table_n = isTable(1) })
P.emit("string_sort", { ab = string.sort("a", "b"), ba = string.sort("b", "a"), eq = string.sort("x", "x"), mixed = string.sort("B", "a"), cmp_not = not string.sort("x", "x") })
-- survival guide
local all = try(function() return SurvivalGuideEntry.getAll() end)
if all ~= "ERR" and all ~= nil then
	local rows = {}
	for i = 0, all:size() - 1 do
		local e = all:get(i)
		rows[#rows + 1] = { try(function() return e:getTitle() end), try(function() return e:getSubCategory() end), try(function() return e:getCategoryImage() end), try(function() return e:getDescription() end) }
	end
	P.emit("survival_guide_count", { n = #rows })
	local chunk = {}
	for i, r in ipairs(rows) do chunk[#chunk + 1] = r if #chunk == 25 or i == #rows then P.emit("survival_guide_" .. i, chunk) chunk = {} end end
else
	P.emit("survival_guide_count", { n = -1 })
end
