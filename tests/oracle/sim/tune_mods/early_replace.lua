-- Tuning mod (spec/sim/tunable-constants.md): replaces the whole table by a new one (a copy) at the top level of a server file, then doubles it.
-- It doubles every number in the global table ZomboidGlobals of the shipped media/lua/shared/defines.lua.
local copy = {}
for k, v in pairs(ZomboidGlobals) do copy[k] = v end
ZomboidGlobals = copy
local factor = 2
for key, value in pairs(ZomboidGlobals) do
    if type(value) == "number" then ZomboidGlobals[key] = value * factor end
end
PZR_TUNE_APPLIED = (PZR_TUNE_APPLIED or 0) + 1
