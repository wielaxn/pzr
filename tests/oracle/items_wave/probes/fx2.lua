-- fx2: what a repair does: condition gained by condition and percentage, failure, items used, experience.
local sm = getScriptManager()
local sqf = freeSquare(true)
local function newp() return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), sqf:getX() + 0.5, sqf:getY() + 0.5, 0) end
local function perkOf(name)
  local pl = PerkFactory.PerkList
  for i = 0, pl:size() - 1 do if tostring(pl:get(i):getType()) == name or pl:get(i):getName() == name then return pl:get(i) end end
end
local function setSkills(p, fixer, level)
  local fs = fixer:getFixerSkills()
  if fs then for i = 0, fs:size() - 1 do local pk = perkOf(fs:get(i):getSkillName()); if pk then p:setPerkLevelDebug(pk:getType(), level) end end end
end
local function findFixing(name)
  local all = ArrayList.new(); sm:getAllFixing(all)
  for i = 0, all:size() - 1 do if all:get(i):getName() == name then return all:get(i) end end
end
local last = ctx.ms()
local function sweep(fname, fixerIdx, L, reps, conds, n)
  local fixing = findFixing(fname)
  local fixer = fixing:getFixers():get(fixerIdx)
  local reqName = fixing:getRequiredItem():get(0)
  local p = newp(); setSkills(p, fixer, L)
  for _, rep in ipairs(reps) do for _, cond in ipairs(conds) do
    local res = {}
    local pct, failp
    for k = 1, n do
      local item = instanceItem(reqName)
      item:setCondition(cond); item:setHaveBeenRepaired(rep)
      pct = FixingManager.getCondRepaired(item, p, fixing, fixer); failp = FixingManager.getChanceOfFail(item, p, fixing, fixer)
      local inv = p:getInventory(); inv:removeAllItems()
      for q = 1, math.max(1, fixer:getNumberOfUse()) do inv:AddItem(fixer:getFixerName()) end
      local g = fixing:getGlobalItem(); if g then for q = 1, math.max(1, g:getNumberOfUse()) do inv:AddItem(g:getFixerName()) end end
      local c0, r0 = item:getCondition(), item:getHaveBeenRepaired()
      local ret = FixingManager.fixItem(item, p, fixing, fixer)
      local d = item:getCondition() - c0
      local key = tostring(d) .. "/" .. tostring(item:getHaveBeenRepaired() - r0)
      res[key] = (res[key] or 0) + 1
      if ctx.ms() - last > 300 then ctx.tick(1) last = ctx.ms() end
    end
    ctx.emit({kind="fx2", fname=fname, idx=fixerIdx, L=L, rep=rep, cond=cond, cmax=instanceItem(reqName):getConditionMax(), pct=pct, fail=failp, n=n, res=res})
  end end
end
sweep("Fix Shotgun", 0, 10, {0, 1, 2, 3, 5, 9}, {0, 1, 2, 3, 4, 5, 6, 7, 8, 9}, 40)
sweep("Fix Trunk Welding", 0, 10, {0, 1, 2, 5}, {0, 10, 33, 50, 77, 95}, 25)
sweep("Fix Trunk Welding", 1, 10, {0, 1}, {0, 50}, 25)
sweep("Fix Revolver_Short", 0, 0, {0}, {0, 3, 9}, 200)
-- inventory and experience effects of one repair
local fixing = findFixing("Fix Trunk Welding")
for fx = 0, 1 do
  local fixer = fixing:getFixers():get(fx)
  local p = newp(); setSkills(p, fixer, 10)
  local inv = p:getInventory(); inv:removeAllItems()
  local item = instanceItem("Base.SmallTrunk1"); item:setCondition(10); inv:AddItem(item)
  for q = 1, 3 do inv:AddItem(fixer:getFixerName()) end
  local g = fixing:getGlobalItem()
  local blow = instanceItem("Base.BlowTorch"); inv:AddItem(blow)
  local function counts()
    local c = {}
    local items = inv:getItems()
    for i = 0, items:size() - 1 do local it = items:get(i); local t = it:getFullType(); c[t] = (c[t] or 0) + 1; if it:IsDrainable() then c[t .. "#uses"] = it:getCurrentUses() end end
    return c
  end
  local xp = p:getXp()
  local function xps() local m = {}; for _, nm in ipairs({"MetalWelding", "Mechanics", "Aiming", "Woodwork", "Maintenance"}) do local pk = perkOf(nm); if pk then m[nm] = xp:getXP(pk:getType()) end end return m end
  local b, x0 = counts(), xps()
  local ret = FixingManager.fixItem(item, p, fixing, fixer)
  local a, x1 = counts(), xps()
  ctx.emit({kind="fx_inv", fixer=fixer:getFixerName(), nuse=fixer:getNumberOfUse(), glob=g and (g:getFixerName() .. "x" .. g:getNumberOfUse()) or nil, before=b, after=a, xp0=x0, xp1=x1, ret=tostring(ret), cond=item:getCondition()})
  local a1 = counts()
  pcall(function() FixingManager.useFixer(p, fixer, item) end)
  ctx.emit({kind="fx_use", fixer=fixer:getFixerName(), after_fix=a1, after_use=counts()})
end
ctx.emit({kind="fx2_done"})
