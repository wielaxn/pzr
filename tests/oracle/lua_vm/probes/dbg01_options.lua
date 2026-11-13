-- debug mode probe 1 (written for this project): process flags and the whole DebugOptions registry
-- usage: run.py dbg01_options            (normal server)
--        run.py dbg01_options --jopt=-Ddebug=true --tag debug   (debug mode server)
T("getDebug", function() return getDebug() end)
T("isDebugEnabled", function() return isDebugEnabled() end)
T("getCore:getDebug", function() return getCore():getDebug() end)
local o = getDebugOptions()
T("count", function() return o:getOptionCount() end)
local n = o:getOptionCount()
for i = 0, n - 1 do
    local opt = o:getOptionByIndex(i)
    out("OPT\t" .. i .. "\t" .. tostring(opt:getName()) .. "\tdefault=" .. tostring(opt:getDefaultValue()) .. "\tdebugOnly=" .. tostring(opt:isDebugOnly()) .. "\tvalue=" .. tostring(opt:getValue()) .. "\ttype=" .. tostring(opt:getType()))
end
-- set every option to the opposite of its default and read back: which options keep the stored value in this mode
local kept, ignored = {}, {}
for i = 0, n - 1 do
    local opt = o:getOptionByIndex(i)
    local d = opt:getDefaultValue()
    opt:setValue(not d)
    local v = opt:getValue()
    if v == (not d) then kept[#kept + 1] = opt:getName() else ignored[#ignored + 1] = opt:getName() end
end
out("STORED_KEPT count=" .. #kept)
out("STORED_IGNORED count=" .. #ignored)
for i = 0, n - 1 do
    local opt = o:getOptionByIndex(i)
    opt:setValue(opt:getDefaultValue())
end
T("getBoolean known debugOnly default true", function() return o:getBoolean("Terrain.RenderTiles.Cutaway") end)
T("setBoolean then getBoolean cutaway false", function() o:setBoolean("Terrain.RenderTiles.Cutaway", false); return o:getBoolean("Terrain.RenderTiles.Cutaway") end)
T("setBoolean lighting render true", function() o:setBoolean("Lighting.Render", true); return o:getBoolean("Lighting.Render") end)
T("getBoolean unknown", function() return o:getBoolean("No.Such.Option") end)
T("setBoolean unknown", function() return o:setBoolean("No.Such.Option", true) end)
T("getOptionByName unknown", function() return o:getOptionByName("No.Such.Option") end)
T("getOptionByIndex out of range", function() return o:getOptionByIndex(n + 5) end)
T("getName root", function() return o:getName() end)
T("slow motion", function() return o:getSlowMotionMultiplier() end)
o:setBoolean("Terrain.RenderTiles.Cutaway", true); o:setBoolean("Lighting.Render", false)
local opt = o:getOptionByName("Terrain.RenderTiles.Cutaway")
T("tooltip", function() return opt:getTooltip() end)
T("getValueAsString", function() return opt:getValueAsString() end)
T("getValueAsLuaString", function() return opt:getValueAsLuaString() end)
T("parent name", function() return opt:getParent():getName() end)
T("save", function() return o:save() end)
