-- Debug-mode extension of the zombie probe (written for this project): reads private fields of every zombie through the debug
-- reflection helpers (the server must run with -Ddebug=true). Writes one line per zombie: the per-zombie stats the sandbox
-- options choose at creation.
local function fieldOf(obj, name)
    local n = getNumClassFields(obj)
    if not n then return nil end
    for i = 0, n - 1 do
        local f = getClassField(obj, i)
        if f and tostring(f):find("%." .. name .. "$") then return getClassFieldVal(obj, f) end
    end
end
function PzrZedStats(emit, tag)
    local zl = getCell():getZombieList()
    for i = 0, zl:size() - 1 do
        local z = zl:get(i)
        local function f(n) local ok, v = pcall(fieldOf, z, n) if ok and v ~= nil then return tostring(v) end return "nil" end
        emit(string.format('{"t":"%s","id":%d,"strength":"%s","memory":"%s","sight":"%s","hearing":"%s","cognition":"%s","speedType":"%s","speedMod":"%s","running":"%s","lunger":"%s","crawling":"%s","useless":"%s","canCrawl":"%s","persistentId":"%s"}',
            tag or "s", z:getOnlineID(), f("strength"), f("memory"), f("sight"), f("hearing"), f("cognition"), f("speedType"), f("speedMod"), f("running"), f("lunger"),
            f("crawling"), f("useless"), f("canCrawlUnderVehicle"), f("persistentId")))
    end
end
