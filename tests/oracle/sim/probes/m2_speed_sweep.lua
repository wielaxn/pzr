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
q = fresh(); upd(q); read("fresh", q)
-- shoes
q = fresh()
local shoes = instanceItem("Base.Shoes_Black")
ctx.emit({tag = "shoes_loc", v = tostring(shoes:getBodyLocation()), cond = shoes:getCondition()})
local ok, err = pcall(function() q:setWornItem(shoes:getBodyLocation(), shoes) end)
ctx.emit({tag = "wear", ok = ok, err = tostring(err)})
pcall(function() q:updateSpeedModifiers() end)
upd(q); read("shoes", q)
shoes:setCondition(0); pcall(function() q:updateSpeedModifiers() end); upd(q); read("shoes_cond0", q)
-- endurance
for _, e in ipairs({1.0, 0.8, 0.75, 0.7, 0.5, 0.45, 0.3, 0.25, 0.2, 0.1, 0.05, 0.0}) do
  q = fresh(); q:getStats():set(CharacterStat.ENDURANCE, e); upd(q, 3); read("endurance_" .. e, q)
end
-- sprinting level
for lv = 0, 10, 2 do
  q = fresh(); q:setPerkLevelDebug(Perks.Sprinting, lv); upd(q); read("sprinting_" .. lv, q)
end
-- running / sprinting flags
q = fresh(); q:setRunning(true); upd(q); read("flag_running", q)
q = fresh(); q:setSprinting(true); upd(q); read("flag_sprinting", q)
q = fresh(); q:setSneaking(true); upd(q); read("flag_sneaking", q)
-- aiming
q = fresh(); q:setIsAiming(true); upd(q); read("aiming", q)
for lv = 0, 10, 5 do q = fresh(); q:setPerkLevelDebug(Perks.Nimble, lv); q:setIsAiming(true); upd(q); read("aiming_nimble_" .. lv, q) end
-- body part injuries
local bd
for _, pi in ipairs({{"Foot_R", 15}, {"Foot_L", 15}, {"UpperLeg_L", 15}, {"Torso_Upper", 1}, {"Hand_R", 1}}) do
  q = fresh(); bd = q:getBodyDamage()
  local bp = bd:getBodyPart(BodyPartType[pi[1]])
  bp:setScratched(true, true); bp:setScratchTime(pi[2])
  upd(q); read("scratch_" .. pi[1] .. "_" .. pi[2], q)
end
q = fresh(); bd = q:getBodyDamage(); bd:getBodyPart(BodyPartType.Foot_R):setFractureTime(30); upd(q); read("fracture_foot_30", q)
q = fresh(); bd = q:getBodyDamage(); bd:getBodyPart(BodyPartType.UpperLeg_L):setAdditionalPain(60); upd(q); read("addpain_leg_60", q)
-- heavy load: items of custom weight
local function load_weight(q, w)
  local it = instanceItem("Base.Plank"); it:setCustomWeight(true); it:setWeight(w); q:getInventory():AddItem(it)
end
for _, w in ipairs({5, 8, 10, 12, 14, 16}) do
  q = fresh(); load_weight(q, w); upd(q, 3); read("load_" .. w, q)
end
-- bag worn
q = fresh()
local bag = instanceItem("Base.Bag_ALICEpack")
pcall(function() q:setWornItem(bag:getBodyLocation(), bag) end)
pcall(function() q:updateSpeedModifiers() end); upd(q); read("bag_alice_empty", q)
ctx.emit({tag = "bag_info", cap = bag:getCapacity(), loc = tostring(bag:getBodyLocation()), runmod = bag:getScriptItem() and bag:getScriptItem():getRunSpeedModifier() or "nil"})
-- adrenaline junkie
q = fresh(); q:getCharacterTraits():add(CharacterTrait.ADRENALINE_JUNKIE); q:getStats():set(CharacterStat.PANIC, 70); upd(q); read("adrenaline_panic70", q)
q = fresh(); q:getStats():set(CharacterStat.PANIC, 70); upd(q); read("panic70_notrait", q)
