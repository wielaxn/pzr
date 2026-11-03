local okset, errset = pcall(function() getSandboxOptions():getOptionByName("NoBlackClothes"):setValue(false) end)
print("setValue", okset, errset)
OUTFITS = { {"ZzO_Props", false, 20000} }
-- Explore probe: dress survivors in named outfits many times and summarise what comes out.
-- Two header lines before this text may define OUTFITS = { {name, female, count}, ... } .
local emit = ...
emit("setValue " .. tostring(okset) .. " " .. tostring(errset) .. " now " .. tostring(getSandboxOptions():getOptionByName("NoBlackClothes"):getValue()))
local function color(c)
  local s = tostring(c)
  local r, g, b, a = string.match(s, "%(([%-%d%.eE]+),([%-%d%.eE]+),([%-%d%.eE]+),([%-%d%.eE]+)%)")
  if r then return tonumber(r), tonumber(g), tonumber(b), tonumber(a) end
  return nil
end
local surv = {}
surv[true] = SurvivorFactory.CreateSurvivor(SurvivorType.Neutral, true)
surv[false] = SurvivorFactory.CreateSurvivor(SurvivorType.Neutral, false)
local function sortedKeys(t)
  local k = {}
  for key, _ in pairs(t) do k[#k+1] = key end
  table.sort(k, function(a, b) return tostring(a) < tostring(b) end)
  return k
end
local function dumpCounts(t, n)
  local parts = {}
  for _, k in ipairs(sortedKeys(t)) do parts[#parts+1] = tostring(k) .. "=" .. t[k] end
  return table.concat(parts, " ")
end
for _, spec in ipairs(OUTFITS) do
  local name, female, n = spec[1], spec[2], spec[3]
  local hv = surv[female]:getHumanVisual()
  local presence, seqs, empties = {}, {}, 0
  local stats = {}   -- per item: hue list, tint list, base idx counts, choice idx counts, decals
  for i = 1, n do
    local iv = ItemVisuals.new()
    hv:dressInNamedOutfit(name, iv)
    local seq = {}
    for j = 0, iv:size() - 1 do
      local v = iv:get(j)
      local t = v:getItemType()
      seq[#seq+1] = t
      presence[t] = (presence[t] or 0) + 1
      local st = stats[t]
      if not st then st = { hueMin = 1e9, hueMax = -1e9, hueSum = 0, hueN = 0, hueNull = 0, r = {}, g = {}, b = {}, base = {}, choice = {}, decal = {}, tintWhite = 0, tintN = 0, hueVals = {} }; stats[t] = st end
      local h = v:getHue()
      if h == nil or h > 1e30 then st.hueNull = st.hueNull + 1 else
        st.hueN = st.hueN + 1; st.hueSum = st.hueSum + h
        if h < st.hueMin then st.hueMin = h end
        if h > st.hueMax then st.hueMax = h end
        local hk = string.format("%.2f", h); st.hueVals[hk] = (st.hueVals[hk] or 0) + 1
      end
      local r, g, b = color(v:getTint())
      if r then
        st.tintN = st.tintN + 1
        if r == 1 and g == 1 and b == 1 then st.tintWhite = st.tintWhite + 1 else
          st.r[#st.r+1] = r; st.g[#st.g+1] = g; st.b[#st.b+1] = b
          local mx = math.max(r, g, b); local mn = math.min(r, g, b)
          st.bri = st.bri or {}; st.sat = st.sat or {}
          st.bri[#st.bri+1] = mx; st.sat[#st.sat+1] = (mx > 0) and ((mx - mn) / mx) or 0
        end
      end
      local bt = v:getBaseTexture(); st.base[bt] = (st.base[bt] or 0) + 1
      local tc = v:getTextureChoice(); st.choice[tc] = (st.choice[tc] or 0) + 1
      local ci = v:getClothingItem()
      local d = v:getDecal(ci); d = tostring(d); st.decal[d] = (st.decal[d] or 0) + 1
    end
    local key = table.concat(seq, ">")
    seqs[key] = (seqs[key] or 0) + 1
    if #seq == 0 then empties = empties + 1 end
  end
  emit("dress " .. name .. " female=" .. tostring(female) .. " n=" .. n .. " empty=" .. empties .. " :: " .. dumpCounts(presence))
  -- the most frequent item order
  local best, bestN = nil, -1
  local nseq = 0
  for k, c in pairs(seqs) do nseq = nseq + 1; if c > bestN then best, bestN = k, c end end
  emit("order " .. name .. " female=" .. tostring(female) .. " sequences=" .. nseq .. " top=" .. tostring(best) .. " x" .. bestN)
  for _, t in ipairs(sortedKeys(stats)) do
    local st = stats[t]
    local function range(a)
      if #a == 0 then return "none" end
      local mn, mx, sum = 1e9, -1e9, 0
      for _, x in ipairs(a) do if x < mn then mn = x end; if x > mx then mx = x end; sum = sum + x end
      return string.format("%.3f..%.3f mean %.3f", mn, mx, sum / #a)
    end
    local hueShow = ""
    local hsbShow = ""
    if st.bri then hsbShow = " bri[" .. range(st.bri) .. "] sat[" .. range(st.sat) .. "]" end
    if st.hueN > 0 then hueShow = string.format("hue n=%d min=%.2f max=%.2f mean=%.3f distinct=%d", st.hueN, st.hueMin, st.hueMax, st.hueSum / st.hueN, (function() local c = 0; for _ in pairs(st.hueVals) do c = c + 1 end return c end)()) end
    emit("stat " .. name .. " f=" .. tostring(female) .. " " .. t .. " :: huenull=" .. st.hueNull .. " " .. hueShow .. " tintwhite=" .. st.tintWhite .. "/" .. st.tintN
      .. hsbShow .. " r[" .. range(st.r) .. "] g[" .. range(st.g) .. "] b[" .. range(st.b) .. "] base{" .. dumpCounts(st.base) .. "} choice{" .. dumpCounts(st.choice) .. "} decal{" .. dumpCounts(st.decal) .. "}")
  end
end
emit("done")
