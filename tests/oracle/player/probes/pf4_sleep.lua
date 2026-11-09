-- pf4: what going to sleep and waking up does on the character: the delay before falling asleep, the wake-up effects by bed type, the forced wake-up rules.
local function g(o, f, ...) local args = {...}; local ok, v = pcall(function() return o[f](o, unpack(args)) end) if ok then return v end return "err:" .. tostring(v) end
local se = getSleepingEvent()
ctx.emit({kind = "api", has_setPlayerFallAsleep = tostring(se ~= nil), delayFn = tostring(newp().getDelayToActuallySleep ~= nil), wakeFn = tostring(se.wakeUp ~= nil)})
local BEDS = {"averageBed", "averageBedPillow", "goodBed", "goodBedPillow", "badBed", "badBedPillow", "floor", "floorPillow"}
-- 1. delay to sleep: the time of day at which the sleep really begins, minus the time at falling asleep
local function delay_cell(label, bed, mk, setup)
  local ds = {}
  local p = mk()
  if setup then setup(p) end
  for i = 1, 120 do
    breathe()
    p:setBedType(bed)
    getGameTime():setTimeOfDay(10.0)
    se:setPlayerFallAsleep(p, 8)
    local d = g(p, "getDelayToActuallySleep")
    if type(d) == "number" then ds[#ds + 1] = d - 10.0 end
  end
  table.sort(ds)
  local s = 0; for _, d in ipairs(ds) do s = s + d end
  ctx.emit({kind = "delay", label = label, bed = bed, n = #ds, min = ds[1], max = ds[#ds], mean = #ds > 0 and s / #ds or nil})
end
for _, b in ipairs(BEDS) do delay_cell("base", b, function() return newp() end) end
delay_cell("insomniac", "averageBed", function() return newp({"INSOMNIAC"}) end)
delay_cell("nightowl", "averageBed", function() return newp({"NIGHT_OWL"}) end)
delay_cell("pain", "averageBed", function() return newp() end, function(p) p:getStats():set(CharacterStat.PAIN, 60); for i = 1, 3 do p:update() end end)
delay_cell("stress", "averageBed", function() return newp() end, function(p) p:getStats():set(CharacterStat.STRESS, 0.8); for i = 1, 3 do p:update() end end)
-- 2. wake-up effects by bed type: fatigue change, neck damage and pain
local function wake_cell(bed, hours, n)
  local df, neckhit, neckdmg, pain = {}, 0, 0, 0
  local p = newp()
  for i = 1, n do
    breathe()
    p:getBodyDamage():RestoreToFullHealth()
    p:getBodyDamage():getBodyPart(BodyPartType.Neck):setAdditionalPain(0)
    p:setBedType(bed)
    p:getStats():set(CharacterStat.FATIGUE, 0.5)
    getGameTime():setTimeOfDay(10.0)
    se:setPlayerFallAsleep(p, hours)
    p:setAsleep(true)
    local f0 = p:getStats():get(CharacterStat.FATIGUE)
    local neck = p:getBodyDamage():getBodyPart(BodyPartType.Neck)
    local h0, a0 = neck:getHealth(), neck:getAdditionalPain()
    local ok, e = pcall(function() se:wakeUp(p) end)
    if not ok then ctx.emit({kind = "wake_err", bed = bed, err = tostring(e)}) return end
    df[#df + 1] = p:getStats():get(CharacterStat.FATIGUE) - f0
    if neck:getHealth() < h0 - 0.001 then neckhit = neckhit + 1; neckdmg = neckdmg + (h0 - neck:getHealth()) end
    pain = pain + (neck:getAdditionalPain() - a0)
    if i == 1 then ctx.emit({kind = "wake_state", asleep = tostring(p:isAsleep())}) end
  end
  table.sort(df)
  local s = 0; for _, d in ipairs(df) do s = s + d end
  ctx.emit({kind = "wake", bed = bed, hours = hours, n = #df, dfat_min = df[1], dfat_max = df[#df], dfat_mean = s / #df, neck_hits = neckhit, neck_mean_dmg = neckhit > 0 and neckdmg / neckhit or 0, neck_pain_mean = pain / #df})
end
for _, b in ipairs(BEDS) do wake_cell(b, 8, 150) end
wake_cell("goodBed", 4, 100); wake_cell("badBed", 4, 100); wake_cell("floor", 16, 100)
-- 3. forced wake-up: the clock passes the wake time
local function wake_clock(label, wake_at, from, to, setup)
  local p = newp()
  p:setBedType("averageBed")
  getGameTime():setTimeOfDay(from)
  p:setForceWakeUpTime(wake_at)
  p:setAsleepTime(0.0)
  p:setAsleep(true)
  if setup then setup(p) end
  getGameTime():setTimeOfDay(to)
  local ok, e = pcall(function() p:update() end)
  local ok2, e2 = pcall(function() p:processWakingUp() end)
  ctx.emit({kind = "wakeclock", label = label, wake_at = wake_at, from = from, to = to, upd_ok = tostring(ok), err = ok and "" or tostring(e), pw_ok = tostring(ok2), err2 = ok2 and "" or tostring(e2), asleep = tostring(p:isAsleep()), asleepTime = p:getAsleepTime()})
end
wake_clock("before", 12.0, 9.0, 10.0)
wake_clock("cross", 12.0, 11.5, 12.5)
wake_clock("cross_midnight", 2.0, 23.5, 0.5)
wake_clock("long_asleep", 20.0, 9.0, 10.0, function(p) p:setAsleepTime(17.0) end)
ctx.emit({kind = "end"})
