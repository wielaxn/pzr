-- logging probe (spec/ui/logging.md): one Lua file run inside the stock dedicated server by tests/oracle/logging/run.py.
-- It writes lines through every Lua-visible log path, reads the category severities back, and optionally floods the console.
local rawemit = ...
local function out(line)
    for _ = 1, 8 do
        if pcall(rawemit, line) then return end
    end
end
local function esc(s) return (tostring(s):gsub("\\", "\\\\"):gsub("\n", "\\n"):gsub("\r", "\\r"):gsub("\t", "\\t")) end

out("P debug flags: getDebug=" .. tostring(getDebug()) .. " isDebugEnabled=" .. tostring(isDebugEnabled()) ..
    " core=" .. tostring(getCore():getDebug()))

-- category severities as the running engine holds them
local types = DebugLog.getDebugTypes()
out("P category count=" .. tostring(types:size()))
for i = 0, types:size() - 1 do
    local t = types:get(i)
    out("P sev " .. tostring(t:name()) .. "=" .. tostring(t:getLogSeverity()) .. " enabled=" .. tostring(t:isEnabled()))
end

-- 1. print and its argument handling
print("LGPROBE print one string")
print("LGPROBE print", "two", 3, nil, true)
print("LGPROBE print multi\nline second line")
print(nil)
print({})
print("")

-- 2. the DebugLog global and the DebugType writers, one line each
DebugLog.log("LGPROBE DebugLog.log string")
DebugLog.log(DebugType.Lua, "LGPROBE DebugLog.log type Lua")
DebugLog.log(DebugType.Zombie, "LGPROBE DebugLog.log type Zombie")
DebugType.Lua:println("LGPROBE Lua println")
DebugType.Lua:debugln("LGPROBE Lua debugln")
DebugType.Lua:warn("LGPROBE Lua warn")
DebugType.Lua:error("LGPROBE Lua error")
DebugType.Lua:trace("LGPROBE Lua trace")
DebugType.Lua:noise("LGPROBE Lua noise")
DebugType.Zombie:println("LGPROBE Zombie println")
DebugType.Zombie:debugln("LGPROBE Zombie debugln")
DebugType.Zombie:warn("LGPROBE Zombie warn")
DebugType.Zombie:error("LGPROBE Zombie error")
DebugType.Network:println("LGPROBE Network println")
DebugType.Mod:println("LGPROBE Mod println")
DebugType.Sound:println("LGPROBE Sound println")
DebugType.Sound:warn("LGPROBE Sound warn")
DebugType.Zombie:debugOnceln("LGPROBE Zombie once")
DebugType.Zombie:debugOnceln("LGPROBE Zombie once")
DebugType.Zombie:warnOnce("LGPROBE Zombie warnOnce")
DebugType.Zombie:warnOnce("LGPROBE Zombie warnOnce")

-- 3. a named log file through the global writer
writeLog("LGPROBE_custom", "LGPROBE writeLog text")
writeLog("LGPROBE_custom", "LGPROBE writeLog second\n")

-- 4. a caught error writes nothing; an uncaught one in an event handler writes the error block
local ok, err = pcall(function() error("LGPROBE caught error") end)
out("P pcall ok=" .. tostring(ok) .. " err=" .. esc(err))
local fired = false
local function boom()
    if fired then return end
    fired = true
    Events.OnTick.Remove(boom)
    local t = nil
    local _ = t.field
end
Events.OnTick.Add(boom)

-- 5. optional flood (only when the file lgflood.txt exists in the cache Lua folder: not needed, the runner passes it as a global)
if PZR_LG_FLOOD then
    local line = string.rep("x", 100)
    for i = 1, PZR_LG_FLOOD do print("LGPROBE flood " .. i .. " " .. line) end
    print("LGPROBE flood end")
end
out("P done")
