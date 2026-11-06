-- M1: movement API of a script-made player: speed variables, positions after updates, what an update does to position.
local ctx = ...
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local gt = getGameTime()
gt:setMultiplier(1.0)
gt:setMultiplier(4.5 / gt:getMultiplier())
local bot = ctx.player()
local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY(), 0)
local function state(tag)
  ctx.emit({tag = tag, x = q:getX(), y = q:getY(), z = q:getZ(), base = q:calculateBaseSpeed(), walk = q:getVariableFloat("WalkSpeed", -1),
    run = q:getVariableFloat("RunSpeed", -1), movespeed = q:getMoveSpeed(), pathspeed = q:getPathSpeed(), speedmod = q:getSpeedMod(),
    running = q:isRunning(), sprinting = q:isSprinting(), sneaking = q:isSneaking(), moving = q:isPlayerMoving(), justmoved = q:isJustMoved(),
    fx = q:getForwardDirectionX(), fy = q:getForwardDirectionY(), dir = tostring(q:getDir())})
end
state("fresh")
q:update()
state("after1")
try("updateMovementRates", function() q:updateMovementRates() return "ok" end)
state("after_umr")
q:setRunning(true)
try("umr2", function() q:updateMovementRates() return "ok" end)
state("running")
q:setSprinting(true)
try("umr3", function() q:updateMovementRates() return "ok" end)
state("sprinting")
q:setSprinting(false); q:setRunning(false); q:setSneaking(true)
try("umr4", function() q:updateMovementRates() return "ok" end)
state("sneaking")
-- try to move
q:setSneaking(false)
try("setMoving", function() q:setMoving(true) return "ok" end)
try("setForwardDirection", function() q:setForwardDirection(1, 0) return "ok" end)
for i = 1, 5 do q:update() end
state("moving5")
try("MoveForward", function() return q:MoveForward(0.1, 1, 0, 0.5) end)
state("after_moveforward")
try("hasAnimPlayer", function() return tostring(q:getAdvancedAnimator()) end)
try("deferred", function() local v = Vector2.new() q:getDeferredMovement(v) return v:getX() .. "," .. v:getY() end)
try("fullSpeedMod", function() return q:getRunSpeedModifier() end)
try("nanimstate", function() return tostring(q:getCurrentState()) end)
