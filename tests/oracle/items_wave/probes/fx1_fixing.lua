-- fx1: repairing with a fixer (sim.crafting.fixing.run.001): the chance of failure and the condition repaired as functions of skill, condition and times repaired,
-- then repeated repairs for the statistics. Uses the script manager's fixings and the fixing manager's calls.
local sm = getScriptManager()
local sqf = freeSquare(true)
local function newp() return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), sqf:getX() + 0.5, sqf:getY() + 0.5, 0) end
local function perkOf(name)
  local pl = PerkFactory.PerkList
  for i = 0, pl:size() - 1 do if tostring(pl:get(i):getType()) == name or pl:get(i):getName() == name then return pl:get(i) end end
end
local function setSkills(p, fixer, level)
  local fs = fixer:getFixerSkills()
  local names = {}
  if fs then
    for i = 0, fs:size() - 1 do
      local sk = fs:get(i)
      names[#names + 1] = sk:getSkillName() .. ":" .. sk:getSkillLevel()
      local pk = perkOf(sk:getSkillName())
      if pk then p:setPerkLevelDebug(pk:getType(), level) end
    end
  end
  return names
end
local all = ArrayList.new()
sm:getAllFixing(all)
ctx.emit({kind="fixings", n=all:size()})
local rows = 0
for fi = 0, all:size() - 1 do
  local fixing = all:get(fi)
  local req = fixing:getRequiredItem()
  local fixers = fixing:getFixers()
  local reqNames = {}
  for i = 0, req:size() - 1 do reqNames[#reqNames + 1] = req:get(i) end
  local fixerNames = {}
  for i = 0, fixers:size() - 1 do fixerNames[#fixerNames + 1] = fixers:get(i):getFixerName() .. "x" .. fixers:get(i):getNumberOfUse() end
  local glob = fixing:getGlobalItem()
  ctx.emit({kind="fixing", name=fixing:getName(), req=reqNames, fixers=fixerNames, mod=fixing:getConditionModifier(), global=glob and (glob:getFixerName() .. "x" .. glob:getNumberOfUse()) or nil})
  for ri = 1, math.min(#reqNames, 2) do
    for fx = 0, fixers:size() - 1 do
      local fixer = fixers:get(fx)
      for _, L in ipairs({0, 2, 5, 8, 10}) do
        local p = newp()
        local sk = setSkills(p, fixer, L)
        for _, rep in ipairs({0, 1, 2, 4}) do
          for _, cf in ipairs({0, 0.5}) do
            local item = instanceItem(reqNames[ri])
            if item then
              local cmax = item:getConditionMax()
              item:setCondition(math.floor(cmax * cf))
              pcall(function() item:setHaveBeenRepaired(rep) end)
              local ok1, ch = pcall(function() return FixingManager.getChanceOfFail(item, p, fixing, fixer) end)
              local ok2, cr = pcall(function() return FixingManager.getCondRepaired(item, p, fixing, fixer) end)
              ctx.emit({kind="fx", f=fi, fname=fixing:getName(), item=reqNames[ri], fixer=fx, fixerName=fixer:getFixerName(), L=L, rep=rep, cond=item:getCondition(), cmax=cmax, fail=ok1 and ch or tostring(ch), repaired=ok2 and cr or tostring(cr), skills=sk})
              rows = rows + 1
            end
          end
        end
      end
    end
  end
  if rows % 200 == 0 then ctx.tick(1) end
end
ctx.emit({kind="fx_reads_done", rows=rows})
-- repeated repairs
local picks = {}
for fi = 0, all:size() - 1 do
  local fixing = all:get(fi)
  local req = fixing:getRequiredItem()
  if req:size() > 0 and fixing:getFixers():size() > 0 and #picks < 12 then picks[#picks + 1] = fi end
end
local last = ctx.ms()
for _, fi in ipairs(picks) do
  local fixing = all:get(fi)
  local fixer = fixing:getFixers():get(0)
  local reqName = fixing:getRequiredItem():get(0)
  for _, L in ipairs({0, 5, 10}) do
    local p = newp()
    setSkills(p, fixer, L)
    local out = {success=0, fail=0, nilret=0, dcond={}, uses={}, xp0=0}
    local xpBefore = {}
    for k = 1, 300 do
      local item = instanceItem(reqName)
      item:setCondition(math.floor(item:getConditionMax() * 0.3))
      local c0 = item:getCondition()
      local inv = p:getInventory()
      -- provision the fixer items and the global item
      local needs = {}
      pcall(function() fixing:getRequiredFixerItems(p, fixer, item, ArrayList.new()) end)
      for n = 1, math.max(1, fixer:getNumberOfUse()) do inv:AddItem(fixer:getFixerName()) end
      local g = fixing:getGlobalItem()
      if g then for n = 1, math.max(1, g:getNumberOfUse()) do inv:AddItem(g:getFixerName()) end end
      local ok, res = pcall(function() return FixingManager.fixItem(item, p, fixing, fixer) end)
      if not ok then out.err = tostring(res) break end
      local d = item:getCondition() - c0
      out.dcond[tostring(d)] = (out.dcond[tostring(d)] or 0) + 1
      out.ret = res and "item" or "nil"
      local rep = 0
      pcall(function() rep = item:getHaveBeenRepaired() end)
      out.rep_last = rep
      inv:removeAllItems()
      if ctx.ms() - last > 300 then ctx.tick(1) last = ctx.ms() end
    end
    ctx.emit({kind="fxrun", fname=fixing:getName(), fixer=fixer:getFixerName(), L=L, item=reqName, res=out})
  end
end
ctx.emit({kind="fx_done"})
