-- Experiment E54 first probe (explore): does a zombie object on the dedicated server have an animator, an action state
-- and a debug text? Our own code.
local emit = ...
local function try(label, fn)
    local ok, r = pcall(fn)
    emit(label .. " => " .. (ok and tostring(r) or ("ERROR " .. tostring(r))))
end
local z
try("IsoZombie.new", function() z = IsoZombie.new(getCell()) return tostring(z) end)
try("action state", function() return tostring(z:getActionStateName()) end)
try("current action context state", function() return tostring(z:getCurrentActionContextStateName()) end)
try("anim debug", function() return z:getAnimationDebug() end)
try("set variable", function() z:setVariable("PzrA", true) return tostring(z:getVariableBoolean("PzrA")) end)
try("animator", function() return tostring(z:getAdvancedAnimator()) end)
try("animator update", function() z:getAdvancedAnimator():update(1.0) return z:getAnimationDebug() end)
try("zombie update", function() z:update() return z:getAnimationDebug() end)
