-- i3: wound state over updates. Each wound kind on Torso_Upper (and Hand_L) of a fresh player at raw multiplier 4.5 and 1: snapshot every 100 updates for 1500 updates
local W = {
  scratch = function(bp) bp:setScratched(true, false) end,
  cut = function(bp) bp:setCut(true) end,
  bite = function(bp) bp:SetBitten(true) end,
  deep = function(bp) bp:generateDeepWound() end,
  deepshard = function(bp) bp:generateDeepShardWound() end,
  fracture = function(bp) bp:generateFracture(30) end,
  burn = function(bp) bp:setBurned() end,
  bleeding = function(bp) bp:generateBleeding() end,
  bullet = function(bp) bp:damageFromFirearm(10) end,
  glass = function(bp) bp:setScratchedWindow(true) end,
}
local order = {"scratch", "cut", "bite", "deep", "deepshard", "fracture", "burn", "bleeding", "bullet", "glass"}
for _, m in ipairs({4.5}) do
  for _, pname in ipairs({"Hand_L", "Torso_Upper"}) do
    for _, w in ipairs(order) do
      setm(m)
      local p = newp()
      local bd = p:getBodyDamage()
      local bp = bd:getBodyPart(BodyPartType[pname])
      local ok, e = pcall(W[w], bp)
      for k = 0, 15 do
        local s = snap(bp)
        local b = bodynums(bd)
        ctx.emit({kind = "time", m = m, part = pname, wound = w, ok = ok, upd = k * 100, s = s, health = b.health, overall = b.overall, pain = stat(p, "PAIN"), inf = b.infected, mood_inj = moodle(p, "INJURED"), mood_bleed = moodle(p, "BLEEDING"), mood_pain = moodle(p, "PAIN")})
        for _ = 1, 100 do p:update() end
      end
    end
  end
end
ctx.emit({kind = "end"})
