-- Lua-Java bridge probe 16: which overload runs for the game's own methods whose candidates differ only in numeric
-- parameter width. Written for this project. Values chosen so the width of the chosen signature shows in the result:
-- 0.1 (float rounding), 2^40+0.5 (int saturates, float drops the fraction), 16777217.5 (float cannot hold it).
-- Each line: label => results. The group list comes from the api_signatures golden (public declared methods).
local rawemit = emit
local function emit(line)
    for _ = 1, 8 do if pcall(rawemit, line) then return end end
end
local BIG = 2 ^ 40 + 0.5
local F24 = 16777217.5
local function R(label, fn, ...)
    local r = pack(pcall(fn, ...))
    local parts = {}
    for i = 2, r.n do parts[#parts + 1] = show(r[i]) end
    emit(label .. " => " .. (r[1] and "ok" or "ERR") .. " n=" .. (r.n - 1) .. " " .. table.concat(parts, " | "))
end
local gt = GameTime.getInstance()
-- static, three-argument clamp with four widths (double, float, int, long)
R("PZMath.clamp(0.1,0,1)", function() return PZMath.clamp(0.1, 0, 1) end)
R("PZMath.clamp(BIG,0,2^41)", function() return PZMath.clamp(BIG, 0, 2 ^ 41) end)
R("PZMath.clamp(F24,0,2^30)", function() return PZMath.clamp(F24, 0, 2 ^ 30) end)
R("PZMath.floor(0.1+5)", function() return PZMath.floor(5.1) end)
R("PZMath.floor(F24)", function() return PZMath.floor(F24) end)
R("PZMath.fastfloor(F24)", function() return PZMath.fastfloor(F24) end)
R("PZMath.fastfloor(BIG)", function() return PZMath.fastfloor(BIG) end)
R("PZMath.abs(-0.5)", function() return PZMath.abs(-0.5) end)
R("PZMath.abs(-BIG)", function() return PZMath.abs(-BIG) end)
R("PZMath.max(0.5,0.25)", function() return PZMath.max(0.5, 0.25) end)
R("PZMath.max(0.5,0.25,0.125)", function() return PZMath.max(0.5, 0.25, 0.125) end)
R("PZMath.max(0.5,0.25,0.125,0.0625)", function() return PZMath.max(0.5, 0.25, 0.125, 0.0625) end)
R("PZMath.max(0.5,0.25,0.125,0.0625,0.03)", function() return PZMath.max(0.5, 0.25, 0.125, 0.0625, 0.03) end)
R("PZMath.min(0.5,0.75)", function() return PZMath.min(0.5, 0.75) end)
R("PZMath.min(0.5,0.75,0.8)", function() return PZMath.min(0.5, 0.75, 0.8) end)
R("PZMath.min(0.5,0.75,0.8,0.9)", function() return PZMath.min(0.5, 0.75, 0.8, 0.9) end)
R("PZMath.min(0.5,0.75,0.8,0.9,0.95)", function() return PZMath.min(0.5, 0.75, 0.8, 0.9, 0.95) end)
R("PZMath.max(0.1,0.1)", function() return PZMath.max(0.1, 0.1) end)
R("PZMath.min(0.1,0.1)", function() return PZMath.min(0.1, 0.1) end)
R("PZMath.max(BIG,1)", function() return PZMath.max(BIG, 1) end)
R("PZMath.min(BIG,BIG+1)", function() return PZMath.min(BIG, BIG + 1) end)
R("KahluaUtil.toDouble(0.5)", function() return KahluaUtil.toDouble(0.5) end)
R("KahluaUtil.toDouble(BIG)", function() return KahluaUtil.toDouble(BIG) end)
R("GameTime.clampHours(0.1) inst", function() return gt:clampHours(0.1) end)
R("GameTime.clampHours(25.5) inst", function() return gt:clampHours(25.5) end)
R("GameTime.clampHours(F24) inst", function() return gt:clampHours(F24) end)
R("GameTime.minHours(0.1) inst", function() return gt:minHours(0.1) end)
R("GameTime.minHours(F24) inst", function() return gt:minHours(F24) end)
R("GameTime.clampHours(0.1,0.1) static", function() return GameTime.clampHours(0.1, 0.1) end)
R("GameTime.clampHours(F24,F24) static", function() return GameTime.clampHours(F24, F24) end)
R("GameTime.minHours(0.1,0.1) static", function() return GameTime.minHours(0.1, 0.1) end)
R("GameTime.minHours(F24,F24) static", function() return GameTime.minHours(F24, F24) end)
R("GameTime.checkHours(0.1,0.1) static", function() return GameTime.checkHours(0.1, 0.1) end)
R("GameTime.checkHours(F24,F24) static", function() return GameTime.checkHours(F24, F24) end)
R("GameTime.checkHours(0.5,0.25) static", function() return GameTime.checkHours(0.5, 0.25) end)
R("ClimateManager.clamp(0.5,0.5,0.5)", function() return ClimateManager.clamp(0.5, 0.5, 0.5) end)
R("ClimateManager.clamp(0.1,0,1)", function() return ClimateManager.clamp(0.1, 0, 1) end)
R("ClimateManager.clamp(0,0.1,1)", function() return ClimateManager.clamp(0, 0.1, 1) end)
R("ClimateManager.clamp(0,1,0.1)", function() return ClimateManager.clamp(0, 1, 0.1) end)
-- random-valued overloads: ten draws each, integer-only results mean the int signature
local function draws(f, ...)
    local t = {}
    for i = 1, 10 do
        local ok, v = pcall(f, ...)
        t[#t + 1] = ok and tostring(v) or "ERR"
    end
    return table.concat(t, ",")
end
R("TemplateText.RandNext(7.5) x10", function() return draws(TemplateText.RandNext, 7.5) end)
R("TemplateText.RandNext(1.5,2.5) x10", function() return draws(TemplateText.RandNext, 1.5, 2.5) end)
R("TemplateText.RandNext(0,100) x10", function() return draws(TemplateText.RandNext, 0, 100) end)
R("TemplateText.RandNext(100) x10", function() return draws(TemplateText.RandNext, 100) end)
-- debug printing: one line to the server log per call; the text shows the width
R("DebugType.print(BIG)", function() return DebugType.General:println(BIG) end)
R("DebugType.print(0.1)", function() return DebugType.General:println(0.1) end)
R("DebugType.print(65)", function() return DebugType.General:println(65) end)
R("DebugType.print(F24)", function() return DebugType.General:println(F24) end)
R("DebugType.print(2.5)", function() return DebugType.General:println(2.5) end)
R("DebugType.print() BIG", function() return DebugType.General:print(BIG) end)
R("DebugType.print() 0.1", function() return DebugType.General:print(0.1) end)
R("DebugType.print() 2.5", function() return DebugType.General:print(2.5) end)
-- integral argument values must pick the same signature as fractional ones (all Lua numbers are doubles)
R("PZMath.abs(-16777217) integral", function() return PZMath.abs(-16777217) end)
R("PZMath.max(16777217,16777219) integral", function() return PZMath.max(16777217, 16777219) end)
R("PZMath.clamp(2^40,0,2^41) integral", function() return PZMath.clamp(2 ^ 40, 0, 2 ^ 41) end)
R("PZMath.floor(16777217) integral", function() return PZMath.floor(16777217) end)
R("GameTime.minHours(5) integral static", function() return GameTime.minHours(16777217, 16777219) end)
R("ClimateManager.clamp(16777217,0,16777219) integral", function() return ClimateManager.clamp(16777217, 0, 16777219) end)
-- classes whose float and double versions store a float either way: expected to look the same
R("Vector2f.set(0.1) then x", function() local v = Vector2f.new(); v:set(0.1); return v:x() end)
R("Vector2f.set(BIG) then x", function() local v = Vector2f.new(); v:set(BIG); return v:x() end)
R("Vector2f.set(0.1,0.2) then y", function() local v = Vector2f.new(); v:set(0.1, 0.2); return v:y() end)
R("Vector3f.set(0.1) then x", function() local v = Vector3f.new(); v:set(0.1); return v:x() end)
R("Vector3f.set(0.1,0.2,0.3) then y", function() local v = Vector3f.new(); v:set(0.1, 0.2, 0.3); return v:y() end)
