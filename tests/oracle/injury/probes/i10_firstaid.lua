-- i10: first aid as data: for each action, doctor level 0..10: duration, completion result and the part after (N trials where the result is random)
local N = tonumber(ctx.cfg and ctx.cfg.fa_n) or 100
local function give(p, full) local it = instanceItem(full); p:getInventory():AddItem(it); return it end
local function mk(level)
  local p = newp()
  p:setPerkLevelDebug(Perks.Doctor, level)
  return p
end
local function acc(t, k, v) t[k] = (t[k] or 0) + v end
for level = 0, 10 do
  -- stitches on a cut
  do
    local c = {}
    local dur
    for i = 1, N do
      breathe()
      local p = mk(level)
      local bp = p:getBodyDamage():getBodyPart(BodyPartType.Torso_Upper)
      bp:setCut(true)
      local cut0, bleed0, pain0 = bp:getCutTime(), bp:getBleedingTime(), bp:getPain()
      local needle = give(p, "Base.SutureNeedle")
      local a = ISStitch:new(p, p, needle, bp, true)
      dur = a:getDuration()
      local ok, v = pcall(function() return a:complete() end)
      acc(c, "n", 1)
      acc(c, "ok_" .. tostring(ok and v), 1)
      acc(c, "stitched", bp:stitched() and 1 or 0)
      acc(c, "addpain", bp:getAdditionalPain())
      acc(c, "stitchtime", bp:getStitchTime())
      acc(c, "cut_after", bp:getCutTime())
      acc(c, "cut_before", cut0)
      acc(c, "bleed_after", bp:getBleedingTime())
      acc(c, "infwound", bp:isInfectedWound() and 1 or 0)
      acc(c, "dirty", 0)
    end
    ctx.emit({kind = "fa", action = "stitch", level = level, dur = dur, c = c})
  end
  -- remove glass
  do
    local c = {}
    local dur
    for i = 1, N do
      breathe()
      local p = mk(level)
      local bp = p:getBodyDamage():getBodyPart(BodyPartType.Hand_L)
      bp:setHaveGlass(true)
      give(p, "Base.Tweezers")
      local a = ISRemoveGlass:new(p, p, bp)
      dur = a:getDuration()
      local ok, v = pcall(function() return a:complete() end)
      acc(c, "n", 1)
      acc(c, "ok_" .. tostring(ok and v), 1)
      acc(c, "glass_left", bp:haveGlass() and 1 or 0)
      acc(c, "addpain", bp:getAdditionalPain())
      acc(c, "deep", bp:deepWounded() and 1 or 0)
      acc(c, "bleeding", bp:bleeding() and 1 or 0)
    end
    ctx.emit({kind = "fa", action = "glass", level = level, dur = dur, c = c})
  end
  -- remove bullet
  do
    local c = {}
    local dur
    for i = 1, N do
      breathe()
      local p = mk(level)
      local bp = p:getBodyDamage():getBodyPart(BodyPartType.Torso_Upper)
      bp:damageFromFirearm(10)
      give(p, "Base.Tweezers")
      local a = ISRemoveBullet:new(p, p, bp)
      dur = a:getDuration()
      local ok, v = pcall(function() return a:complete() end)
      acc(c, "n", 1)
      acc(c, "ok_" .. tostring(ok and v), 1)
      acc(c, "bullet_left", bp:haveBullet() and 1 or 0)
      acc(c, "addpain", bp:getAdditionalPain())
      acc(c, "deep", bp:deepWounded() and 1 or 0)
      acc(c, "deeptime", bp:getDeepWoundTime())
      acc(c, "bleeding", bp:bleeding() and 1 or 0)
    end
    ctx.emit({kind = "fa", action = "bullet", level = level, dur = dur, c = c})
  end
  -- bandage durations by level (cut)
  do
    local p = mk(level)
    local bp = p:getBodyDamage():getBodyPart(BodyPartType.Torso_Upper)
    bp:setCut(true)
    local it = give(p, "Base.Bandage")
    local a = ISApplyBandage:new(p, p, it, bp, true)
    local d1 = a:getDuration()
    local d2 = ISDisinfect:new(p, p, give(p, "Base.AlcoholWipes"), bp):getDuration()
    local d3 = ISSplint:new(p, p, give(p, "Base.Splint"), give(p, "Base.RippedSheets"), bp):getDuration()
    ctx.emit({kind = "fa", action = "durations", level = level, bandage = d1, disinfect = d2, splint = d3, doctorLevel = a.doctorLevel})
  end
end
ctx.emit({kind = "end"})
