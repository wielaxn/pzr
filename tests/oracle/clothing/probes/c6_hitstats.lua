-- c6: random damage from a zombie (zombie, "", n): histograms over N calls for several outfits. Per call: the body part that got the new
-- injury, its kind, the returned value, and the change of condition and holes of every worn item. Between calls the body is restored.
local _ok, _err = pcall(function()
local p = newp(3)
local bd = p:getBodyDamage()
local z = IsoZombie.new(cell) z:setX(bot:getX() + 4) z:setY(bot:getY()) z:setZ(0)
local function kinds(bp)
  local k = ""
  if bp:bitten() then k = k .. "B" end
  if bp:scratched() then k = k .. "S" end
  if bp:isCut() then k = k .. "C" end
  if bp:isDeepWounded() then k = k .. "D" end
  return k
end
local function run(name, fulls, N, arg, conds)   -- arg is the body part index (0 to 16) the call wounds; fresh items for every call
  local hist, ret = {}, {t = 0, f = 0}
  for n = 1, N do
    bd:RestoreToFullHealth()
    p:clearWornItems()
    local its, h0, c0 = {}, {}, {}
    for i, f in ipairs(fulls) do
      its[i] = wear(p, f)
      if conds then its[i]:setCondition(conds) end
      h0[i] = its[i]:getHolesNumber(); c0[i] = its[i]:getCondition()
    end
    local r = bd:AddRandomDamageFromZombie(z, "", arg)
    if r then ret.t = ret.t + 1 else ret.f = ret.f + 1 end
    local part, kind = "none", ""
    for i = 0, 16 do
      local k = kinds(bd:getBodyPart(BodyPartType.FromIndex(i)))
      if k ~= "" then part = tostring(i); kind = k; break end
    end
    local key = part .. ":" .. kind
    local ent = hist[key] or {n = 0, cond = {}, holes = {}}
    ent.n = ent.n + 1
    for i, it in ipairs(its) do
      local ck = i .. ":" .. (it:getCondition() - c0[i]); ent.cond[ck] = (ent.cond[ck] or 0) + 1
      local dh = it:getHolesNumber() - h0[i]
      if dh ~= 0 then local hk = i .. ":" .. dh; ent.holes[hk] = (ent.holes[hk] or 0) + 1 end
    end
    hist[key] = ent
  end
  for key, e in pairs(hist) do
    ctx.emit({kind = "hist", name = name, arg = arg, N = N, key = key, n = e.n, cond = e.cond, holes = e.holes, ret_t = ret.t, ret_f = ret.f, worn = table.concat(fulls, ",")})
  end
end
local PARTS_ALL = {}
for i = 0, 16 do PARTS_ALL[#PARTS_ALL + 1] = i end
local second = rawget(_G, "PZR_C6_SECOND")      -- a session that sets this global before the file runs only the second half of the cells
if not second then for _, part in ipairs(PARTS_ALL) do run("naked", {}, 1000, part) end end
local cells = {
  {"Base.Jacket_Padded", {6, 7, 9, 2}}, {"Base.Jacket_Leather", {6, 9}}, {"Base.Shirt_Denim", {6}}, {"Base.Hat_BalaclavaFull", {8}},
  {"Base.Gloves_BoxingRed", {0}}, {"Base.Hat_GasMask", {8}}, {"Base.Hat_HockeyHelmet", {8}}, {"Base.ThighProtective_R", {12}},
  {"Base.IceHockeyNeckGuard", {9}}, {"Base.Cuirass_Metal", {6}}, {"Base.Shoes_HideBoots", {15}}, {"Base.Gloves_LeatherGlovesBrown", {0}},
}
local cells2 = {
  {"Base.Vest_Hunting_Grey", {6}}, {"Base.Gorget_Rag", {9}}, {"Base.Shoes_Black", {15}}, {"Base.Trousers_Denim", {11}}, {"Base.Gloves_IceHockeyGloves_White", {0}},
  {"Base.Codpiece_Metal", {10}}, {"Base.Shinpad_R_Rigid", {14}}, {"Base.WeldingMask", {8}}, {"Base.Hat_ImprovisedGasMask", {8}}, {"Base.Shoulderpad_Wood_R", {5}},
  {"Base.Vambrace_FullMetal_Right", {3}}, {"Base.Cuirass_MetalScrap", {6}}, {"Base.Hat_FootballHelmet", {8}},
  {"Base.Jacket_Leather", {6}, 5}, {"Base.Jacket_Leather", {6}, 2}, {"Base.Shoes_HideBoots", {15}, 15}, {"Base.Hat_HockeyHelmet", {8}, 3}, {"Base.Cuirass_Metal", {6}, 2},
}
for _, c in ipairs(second and cells2 or cells) do
  for _, part in ipairs(c[2]) do run(c[1] .. (c[3] and ("@" .. c[3]) or ""), {c[1]}, second and 2000 or 4000, part, c[3]) end
end
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c6_hitstats", err = tostring(_err)}) end
