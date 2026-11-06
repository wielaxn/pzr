-- M2: sweep of the inputs of the walk and run speed variables on a script-made player.
local ctx = ...
local gt = getGameTime()
gt:setMultiplier(1.0); gt:setMultiplier(4.5 / gt:getMultiplier())
local bot = ctx.player()
local function fresh()
  return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY(), 0)
end
local function read(tag, q)
  ctx.emit({tag = tag, base = q:calculateBaseSpeed(), walk = q:getVariableFloat("WalkSpeed", -1), run = q:getVariableFloat("RunSpeed", -1),
    strafe = q:getVariableFloat("StrafeSpeed", -1), injury = q:getVariableFloat("WalkInjury", -1), idle = q:getVariableFloat("IdleSpeed", -1),
    fsm = q:getRunSpeedModifier(), en = q:getStats():get(CharacterStat.ENDURANCE), enl = q:getMoodles():getMoodleLevel(MoodleType.ENDURANCE),
    hvl = q:getMoodles():getMoodleLevel(MoodleType.HEAVY_LOAD), maxw = q:getMaxWeight(), w = q:getInventory():getCapacityWeight(),
    sneak = q:getSneakLimpSpeedScale(), pathspeed = q:getPathSpeed()})
end
local function upd(q, n) for i = 1, n or 2 do q:update() end end
local q
for _, k in ipairs({0, 1, 2, 3, 4, 5, 6, 7, 8, 9}) do
  q = fresh()
  for i = 1, k do q:getInventory():AddItem(instanceItem("Base.Plank")) end
  upd(q, 3); read("planks_" .. k, q)
end
for _, name in ipairs({"Base.Bag_ALICEpack", "Base.Bag_DuffelBag", "Base.Bag_Schoolbag", "Base.Bag_BigHikingBag", "Base.Bag_FannyPackFront"}) do
  q = fresh(); local b = instanceItem(name)
  local loc = b:canBeEquipped()
  local ok, err = pcall(function() q:setWornItem(loc, b) end)
  pcall(function() q:updateSpeedModifiers() end); upd(q); read("bag_" .. name .. "_" .. tostring(loc) .. tostring(ok), q)
  local sc = b:getScriptItem()
  ctx.emit({tag = "bagscript", name = name, runmod = sc:getRunSpeedModifier(), cap = b:getCapacity(), worn = q:getWornItems():size()})
end
q = fresh(); q:getCharacterTraits():add(CharacterTrait.ADRENALINE_JUNKIE); q:getStats():set(CharacterStat.PANIC, 70); upd(q); read("adrenaline_panic70", q)
ctx.emit({tag = "panic_level", v = q:getMoodles():getMoodleLevel(MoodleType.PANIC)})
q = fresh(); q:getStats():set(CharacterStat.PANIC, 70); upd(q); read("panic70_notrait", q)
-- thermoregulator movement modifier readable?
q = fresh(); upd(q)
ctx.emit({tag = "thermo", v = tostring(q:getBodyDamage():getThermoregulator():getMovementModifier())})
