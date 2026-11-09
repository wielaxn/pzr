-- context: menu
-- Spec: spec/ui/options.md O11, O14 to O17. The cache directory as Lua sees it: which files exist, the file API rules (extensions, "..", create flag, append),
-- the resolution list, sandbox presets, server list. Creates (and leaves) files named pzr_c_probe*.txt in <cache>/Lua only.
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR" end
local exists = {}
for _, n in ipairs({ "keysB42.ini", "keys.ini", "layout.ini", "entityLayout.ini", "emote.ini", "ModOptions.ini", "pz_modlist_settings.cfg", "invited.ini", "host.ini",
	"CheatPanel.ini", "saved_outfits.txt", "saved_builds.txt", "screenresolution.ini", "LuaGlobals.log", "pzr_c_probe.txt" }) do
	exists[n] = try(cacheFileExists, n)
end
P.emit("cache_files", exists)
local function readAll(name)
	local r = try(getFileReader, name, false)
	if r == "ERR" or r == nil then return nil end
	local lines = {}
	local l = r:readLine()
	while l do lines[#lines + 1] = l l = r:readLine() end
	r:close()
	return lines
end
local k = readAll("keysB42.ini")
P.emit("keys_file", { lines = k and #k or -1, first = k and k[1] or "nil", sections = (function() local t = {} if k then for _, l in ipairs(k) do if l:sub(1, 1) == "[" then t[#t + 1] = l end end end return t end)() })
local modes = try(function() return getCore():getScreenModes() end)
local m = {}
if type(modes) == "table" then for i = 1, math.min(#modes, 10) do m[i] = "[" .. tostring(modes[i]) .. "]" end end
P.emit("screen_modes", { n = type(modes) == "table" and #modes or -1, first10 = m })
local presets = try(getSandboxPresets)
P.emit("sandbox_presets", { n = (presets ~= "ERR" and presets ~= nil) and presets:size() or -1 })
local servers = try(getServerList)
P.emit("server_list", { n = type(servers) == "table" and #servers or -1, file = try(getServerListFile) })
-- file API rules
local res = {}
local w = try(getFileWriter, "pzr_c_probe.txt", true, false)
res.create_write = (w ~= nil and w ~= "ERR")
if res.create_write then w:write("one\n") w:write("two\n") w:close() end
local w2 = try(getFileWriter, "pzr_c_probe.txt", true, true)
if w2 ~= nil and w2 ~= "ERR" then w2:write("three\n") w2:close() end
local lines = readAll("pzr_c_probe.txt")
res.lines_after_append = lines and #lines or -1
res.line3 = lines and lines[3] or "nil"
local w3 = try(getFileWriter, "pzr_c_probe.txt", true, false)
if w3 ~= nil and w3 ~= "ERR" then w3:write("x") w3:close() end
local l2 = readAll("pzr_c_probe.txt")
res.lines_after_truncate = l2 and #l2 or -1
res.dotdot_writer = tostring(try(getFileWriter, "../pzr_c_probe_bad.txt", true, false))
res.dotdot_reader = tostring(try(getFileReader, "../options.ini", false))
res.ext_bin_writer = tostring(try(getFileWriter, "pzr_c_probe.bin", true, false))
res.ext_lua_writer = tostring(try(getFileWriter, "pzr_c_probe.lua", true, false))
res.reader_missing_nocreate = tostring(try(getFileReader, "pzr_c_missing.txt", false))
local rc = try(getFileReader, "pzr_c_created.txt", true)
res.reader_missing_create = (rc ~= nil and rc ~= "ERR")
if res.reader_missing_create then rc:close() end
res.created_exists = try(cacheFileExists, "pzr_c_created.txt")
local sub = try(getFileWriter, "pzr_c_sub/probe.txt", true, false)
res.subdir_writer = (sub ~= nil and sub ~= "ERR")
if res.subdir_writer then sub:close() end
res.subdir_exists = try(cacheFileExists, "pzr_c_sub/probe.txt")
P.emit("file_api", res)
