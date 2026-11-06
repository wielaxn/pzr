-- i4: the medical timed actions the server holds: construct, read duration, validity, run the completion step, read the part afterwards
local function dump(o)
  local t = {}
  for k, v in pairs(o) do
    local tv = type(v)
    if tv == "number" or tv == "boolean" or tv == "string" then t[#t + 1] = tostring(k) .. "=" .. tostring(v)
    else t[#t + 1] = tostring(k) .. ":" .. tv end
  end
  table.sort(t)
  return table.concat(t, ",")
end
local function give(p, full, n)
  local its = {}
  for i = 1, (n or 1) do local it = instanceItem(full); p:getInventory():AddItem(it); its[#its + 1] = it end
  return its[1]
end
local function try2(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind = "act", label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local p = newp()
local bd = p:getBodyDamage()
local bp = bd:getBodyPart(BodyPartType.Hand_L)
bp:setCut(true)
local bandage = give(p, "Base.Bandage")
local ok, a = pcall(function() return ISApplyBandage:new(p, p, bandage, bp, true) end)
ctx.emit({kind = "act", label = "ISApplyBandage:new", ok = ok, v = ok and dump(a) or tostring(a)})
if ok then
  try2("isValid", function() return a:isValid() end)
  try2("getDuration", function() return a:getDuration() end)
  try2("complete", function() return a:complete() end)
  ctx.emit({kind = "act", label = "part after bandage", s = snap(bp)})
end
local p2 = newp()
local bp2 = p2:getBodyDamage():getBodyPart(BodyPartType.Hand_L)
bp2:setCut(true)
local needle = give(p2, "Base.SutureNeedle")
local ok, a = pcall(function() return ISStitch:new(p2, p2, needle, bp2, true) end)
ctx.emit({kind = "act", label = "ISStitch:new", ok = ok, v = ok and dump(a) or tostring(a)})
if ok then
  try2("isValid", function() return a:isValid() end)
  try2("getDuration", function() return a:getDuration() end)
  try2("complete", function() return a:complete() end)
  ctx.emit({kind = "act", label = "part after stitch", s = snap(bp2)})
end
local p3 = newp()
local bp3 = p3:getBodyDamage():getBodyPart(BodyPartType.Hand_L)
bp3:setHaveGlass(true)
local tw = give(p3, "Base.Tweezers")
local ok, a = pcall(function() return ISRemoveGlass:new(p3, p3, bp3) end)
ctx.emit({kind = "act", label = "ISRemoveGlass:new", ok = ok, v = ok and dump(a) or tostring(a)})
if ok then
  try2("isValid", function() return a:isValid() end)
  try2("getDuration", function() return a:getDuration() end)
  try2("complete", function() return a:complete() end)
  ctx.emit({kind = "act", label = "part after glass", s = snap(bp3)})
end
local p4 = newp()
local bp4 = p4:getBodyDamage():getBodyPart(BodyPartType.Hand_L)
bp4:damageFromFirearm(10)
give(p4, "Base.Tweezers")
local ok, a = pcall(function() return ISRemoveBullet:new(p4, p4, bp4) end)
ctx.emit({kind = "act", label = "ISRemoveBullet:new", ok = ok, v = ok and dump(a) or tostring(a)})
if ok then
  try2("isValid", function() return a:isValid() end)
  try2("getDuration", function() return a:getDuration() end)
  try2("complete", function() return a:complete() end)
  ctx.emit({kind = "act", label = "part after bullet", s = snap(bp4)})
end
local p5 = newp()
local bp5 = p5:getBodyDamage():getBodyPart(BodyPartType.Hand_L)
bp5:setCut(true)
local alc = give(p5, "Base.AlcoholWipes")
local ok, a = pcall(function() return ISDisinfect:new(p5, p5, alc, bp5) end)
ctx.emit({kind = "act", label = "ISDisinfect:new", ok = ok, v = ok and dump(a) or tostring(a)})
if ok then
  try2("isValid", function() return a:isValid() end)
  try2("getDuration", function() return a:getDuration() end)
  try2("complete", function() return a:complete() end)
  ctx.emit({kind = "act", label = "part after disinfect", s = snap(bp5)})
end
local p6 = newp()
local bp6 = p6:getBodyDamage():getBodyPart(BodyPartType.LowerLeg_L)
bp6:generateFracture(30)
local sp = give(p6, "Base.Splint")
give(p6, "Base.RippedSheets")
local ok, a = pcall(function() return ISSplint:new(p6, p6, bp6, sp, true) end)
ctx.emit({kind = "act", label = "ISSplint:new", ok = ok, v = ok and dump(a) or tostring(a)})
if ok then
  try2("isValid", function() return a:isValid() end)
  try2("getDuration", function() return a:getDuration() end)
  try2("complete", function() return a:complete() end)
  ctx.emit({kind = "act", label = "part after splint", s = snap(bp6)})
end
local p7 = newp()
local bp7 = p7:getBodyDamage():getBodyPart(BodyPartType.Hand_L)
bp7:setCut(true)
local b7 = give(p7, "Base.Bandage")
bp7:setBandaged(true, 4, false, "Bandage")
local ok, a = pcall(function() return ISCleanBandage:new(p7, p7, b7, bp7) end)
ctx.emit({kind = "act", label = "ISCleanBandage:new", ok = ok, v = ok and dump(a) or tostring(a)})
if ok then
  try2("isValid", function() return a:isValid() end)
  try2("getDuration", function() return a:getDuration() end)
  try2("complete", function() return a:complete() end)
  ctx.emit({kind = "act", label = "part after clean", s = snap(bp7)})
end
ctx.emit({kind = "end"})
