-- i6: bandages: the completion step with and without the start step, item kinds, wound kinds; then the splint and the bandage cleaning signatures
local function give(p, full) local it = instanceItem(full); p:getInventory():AddItem(it); return it end
local function ev(label, t) t.kind = "bandage"; t.label = label; ctx.emit(t) end
local function run(item_type, wound, partname, with_start, level)
  local p = newp()
  if level then p:setPerkLevelDebug(Perks.Doctor, level) end
  local bd = p:getBodyDamage()
  local bp = bd:getBodyPart(BodyPartType[partname])
  if wound == "cut" then bp:setCut(true) elseif wound == "scratch" then bp:setScratched(true, false) elseif wound == "deep" then bp:generateDeepWound() elseif wound == "bite" then bp:SetBitten(true) elseif wound == "none" then end
  local it = give(p, item_type)
  local ok, a = pcall(function() return ISApplyBandage:new(p, p, it, bp, true) end)
  if not ok then return {err = tostring(a)} end
  local r = {}
  if with_start then r.start_ok, r.start_v = pcall(function() return a:start() end); r.start_v = tostring(r.start_v) end
  r.dur = a:getDuration()
  local ok2, v = pcall(function() return a:complete() end)
  r.complete = ok2 and v or tostring(v)
  local s = snap(bp)
  r.bandaged = s.bandaged; r.life = s.BandageLife; r.dirty = s.BandageDirty; r.blt = s.BleedingTime; r.bleeding = s.bleeding; r.alcohol = s.AlcoholLevel
  pcall(function() r.btype = bp:getBandageType() end)
  r.inv_bandage = p:getInventory():containsType((string.gsub(item_type, "^Base%.", "")))
  r.s = s
  return r
end
for _, with_start in ipairs({false, true}) do
  local r = run("Base.Bandage", "cut", "Hand_L", with_start)
  r.with_start = with_start
  ev("bandage cut Hand_L", r)
end
for _, it in ipairs({"Base.Bandage", "Base.AlcoholBandage", "Base.Bandaid", "Base.RippedSheets", "Base.AlcoholRippedSheets", "Base.DenimStrips", "Base.LeatherStrips", "Base.BandageDirty", "Base.RippedSheetsDirty"}) do
  local r = run(it, "cut", "UpperArm_L", true)
  r.item = it
  ev("bandage kinds", r)
end
for _, w in ipairs({"none", "scratch", "cut", "deep", "bite"}) do
  local r = run("Base.Bandage", w, "Torso_Upper", true)
  r.wound = w
  ev("bandage wounds", r)
end
-- splint: plank and sheet in the positions the new() call expects (fields seen: plank, rippedSheet, bodyPart)
for _, pl in ipairs({"Base.Splint", "Base.Plank", "Base.TreeBranch2", "Base.Stick", "Base.WoodenStick"}) do
  local p = newp()
  local bp = p:getBodyDamage():getBodyPart(BodyPartType.LowerLeg_L)
  bp:generateFracture(30)
  local plank = give(p, pl)
  local sheet = give(p, "Base.RippedSheets")
  local ok, a = pcall(function() return ISSplint:new(p, p, plank, sheet, bp) end)
  local row = {pl = pl, new_ok = ok}
  if ok then
    row.dur = a:getDuration()
    local ok2, v = pcall(function() return a:complete() end)
    row.complete = ok2 and v or tostring(v)
    row.s = snap(bp)
    pcall(function() row.splintitem = tostring(bp:getSplintItem()) end)
  else row.err = tostring(a) end
  ev("splint", row)
end
-- clean bandage: try argument shapes
do
  local p = newp()
  local bp = p:getBodyDamage():getBodyPart(BodyPartType.Hand_L)
  bp:setCut(true)
  local b = give(p, "Base.Bandage")
  bp:setBandaged(true, 4, false, "Bandage")
  local bd2 = give(p, "Base.BandageDirty")
  for i, f in ipairs({
    function() return ISCleanBandage:new(p, p, bd2, bp) end,
    function() return ISCleanBandage:new(p, bd2) end,
    function() return ISCleanBandage:new(p, p, bp) end,
    function() return ISCleanBandage:new(p, bp, bd2) end,
  }) do
    local ok, a = pcall(f)
    local row = {shape = i, new_ok = ok}
    if ok then
      row.dur = a:getDuration()
      local ok2, v = pcall(function() return a:complete() end)
      row.complete = ok2 and v or tostring(v)
      row.s = snap(bp)
    else row.err = tostring(a) end
    ev("clean", row)
  end
end
ctx.emit({kind = "end"})
