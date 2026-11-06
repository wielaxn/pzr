-- j5: the wound of a zombie attack called on the body (N draws): kind shares, the wound numbers and the infection flag, by part, by trait and by the Transmission option;
-- also the names of the sandbox options that mention fall, transmission, injury or infection.
local T0 = ctx.ms()
do
  local names = {}
  for i = 0, 400 do
    local ok, o = pcall(function() return so:getOptionByIndex(i) end)
    if not ok or o == nil then break end
    local ok2, nm = pcall(function() return o:getName() end)
    if ok2 and nm and (string.find(string.lower(nm), "fall") or string.find(string.lower(nm), "transm") or string.find(string.lower(nm), "injur") or string.find(string.lower(nm), "infect") or string.find(string.lower(nm), "wound") or string.find(string.lower(nm), "mortal") or string.find(string.lower(nm), "heal") or string.find(string.lower(nm), "damage") or string.find(string.lower(nm), "bleed")) then
      local okv, v = pcall(function() return o:getValue() end)
      names[#names + 1] = nm .. "=" .. tostring(okv and v or "?")
    end
  end
  ctx.emit({kind = "options", names = table.concat(names, "; ")})
end
local z = IsoZombie.new(getCell())
z:setX(bot:getX() + 4); z:setY(bot:getY()); z:setZ(0)
setm(4.5)
local function sig(bp)
  if bp:bitten() then return "bite" end
  if bp:isCut() then return "cut" end
  if bp:scratched() then return "scratch" end
  if bp:isDeepWounded() then return "deep" end
  return "none"
end
local function attacks(tag, p, partidx, N, extra)
  local bd = p:getBodyDamage()
  local bp = bd:getBodyPart(BodyPartType.FromIndex(partidx))
  local cnt, inf, bleed, pain, t, ret = {}, {}, {}, {}, {}, {t = 0, f = 0}
  for i = 1, N do
    if i % 20 == 0 then breathe() end
    bd:RestoreToFullHealth()
    local r = bd:AddRandomDamageFromZombie(z, "", partidx)
    if r then ret.t = ret.t + 1 else ret.f = ret.f + 1 end
    local k = sig(bp)
    cnt[k] = (cnt[k] or 0) + 1
    if bp:IsInfected() then inf[k] = (inf[k] or 0) + 1 end
    local s = snap(bp)
    bleed[k] = (bleed[k] or 0) + (s.BleedingTime or 0)
    pain[k] = (pain[k] or 0) + (s.Pain or 0)
    local tm = (k == "bite" and s.BiteTime) or (k == "cut" and s.CutTime) or (k == "scratch" and s.ScratchTime) or (k == "deep" and s.DeepWoundTime) or 0
    t[k] = (t[k] or 0) + tm
  end
  local row = {kind = "attack", tag = tag, part = PARTS[partidx + 1], N = N, count = cnt, infected = inf, bleedsum = bleed, painsum = pain, timesum = t, ret_t = ret.t, ret_f = ret.f, ms = ctx.ms() - T0}
  if extra then for k, v in pairs(extra) do row[k] = v end end
  ctx.emit(row)
end
local P = {Hand_L = 0, ForeArm_L = 2, UpperArm_L = 4, Torso_Upper = 6, Torso_Lower = 7, Head = 8, Neck = 9, Groin = 10, UpperLeg_L = 11, LowerLeg_L = 13, Foot_L = 15}
-- 1. bare character, every part, 1000 attacks
do
  local p = newp()
  for i = 0, 16 do attacks("bare", p, i, 1000) end
end
-- 2. traits on three parts
for _, tr in ipairs({"THICK_SKINNED", "THIN_SKINNED", "RESILIENT", "PRONE_TO_ILLNESS", "FAST_HEALER", "SLOW_HEALER"}) do
  local p = newp({tr})
  for _, i in ipairs({2, 6, 8}) do attacks(tr, p, i, 1000) end
end
-- 3. the Transmission option (named by the options list above), three parts
local name
for _, nm in ipairs({"ZombieLore.Transmission", "Transmission", "ZombieLore.Transmission "}) do
  local ok = pcall(function() so:getOptionByName(nm):getValue() end)
  if ok then name = nm break end
end
ctx.emit({kind = "transname", name = name})
if name then
  local keep = optget(name)
  for _, v in ipairs({1, 2, 3, 4}) do
    opt(name, v)
    local p = newp()
    for _, i in ipairs({2, 6, 8}) do attacks("transmission " .. v, p, i, 1000, {transmission = v}) end
    -- makers: zombie scratch and laceration and bite on Hand_L
    local bd = p:getBodyDamage(); local bp = bd:getBodyPart(BodyPartType.Hand_L)
    local c = {}
    for _, mk in ipairs({"scratch", "cut", "bite"}) do
      local n = 0
      for i = 1, 1000 do
        if i % 50 == 0 then breathe() end
        bd:RestoreToFullHealth()
        if mk == "scratch" then bp:setScratched(true, false) elseif mk == "cut" then bp:setCut(true, false) else bp:SetBitten(true) end
        if bp:IsInfected() then n = n + 1 end
      end
      c[mk] = n
    end
    ctx.emit({kind = "transmaker", transmission = v, infected_of_1000 = c})
  end
  opt(name, keep)
end
