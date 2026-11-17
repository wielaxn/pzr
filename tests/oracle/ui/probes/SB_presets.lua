-- context: menu
-- The preset functions of the sandbox options in the stock client: save, list, load, delete and the names they refuse; the file stays in the scratch cache's Sandbox Presets folder.
-- Rows: sb_presets. Public Lua API only.
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f) local ok, v = pcall(f) if ok then return S(v) end return "err:" .. S(v):sub(1, 100) end
P.wait(60)
local o = getSandboxOptions()
o:getOptionByName("Zombies"):setValue(2)
o:getOptionByName("DayLength"):setValue(7)
local rows = {}
local function row(name, v) rows[#rows + 1] = name .. "=" .. v end
row("save", try(function() return o:savePresetFile("pzr kept") end))
row("saveBad", try(function() return o:savePresetFile("a/b") end))
row("saveEmpty", try(function() return o:savePresetFile("") end))
row("valid", try(function() return SandboxOptions.isValidPresetName("ok name") end) .. "," .. try(function() return SandboxOptions.isValidPresetName("a.b") end))
row("list", try(function() local l = getSandboxPresets() local t = {} for i = 0, l:size() - 1 do t[#t + 1] = l:get(i) end return table.concat(t, ",") end))
o:getOptionByName("Zombies"):setValue(5)
row("load", try(function() return o:loadPresetFile("pzr kept") end))
row("afterLoad", try(function() return o:getOptionByName("Zombies"):getValue() .. "/" .. o:getOptionByName("DayLength"):getValue() end))
row("loadMissing", try(function() return o:loadPresetFile("none") end))
row("saveAgain", try(function() return o:savePresetFile("pzr deleted") end))
row("del", try(function() return deleteSandboxPreset("pzr deleted") end))
row("delMissing", try(function() return deleteSandboxPreset("none") end))
row("list2", try(function() local l = getSandboxPresets() local t = {} for i = 0, l:size() - 1 do t[#t + 1] = l:get(i) end return table.concat(t, ",") end))
P.emit("sb_presets", { r = table.concat(rows, " ; ") })
P.done()
