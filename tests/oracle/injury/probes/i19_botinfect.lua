-- i19: the connected bot's own character (simulated by the server) infected with the 30-second mortality: its statistics and moodles until death
local function mort(v) so:getOptionByName("ZombieLore.Mortality"):setValue(v) end
mort(3)
local b = bot
local bd = b:getBodyDamage()
ctx.emit({kind = "bot0", dead = b:isDead(), health = bd:getHealth(), inf = bd:IsInfected()})
local age0 = gt:getWorldAgeHours()
bd:setInfected(true)
local last = -1
for k = 1, 700 do
  ctx.tick(1)
  if k % 10 == 1 or b:isDead() then
    ctx.emit({kind = "botinf", k = k, hours = gt:getWorldAgeHours() - age0, dead = b:isDead(), health = bd:getHealth(), dur = bd:getInfectionMortalityDuration(), itime = bd:getInfectionTime(), apparent = bd:getApparentInfectionLevel(), inf = stat(b, "ZOMBIE_INFECTION"), fever = stat(b, "ZOMBIE_FEVER"), sick = stat(b, "SICKNESS"), sick_m = moodle(b, "SICK"), zombie_m = moodle(b, "ZOMBIE"), temp = stat(b, "TEMPERATURE")})
  end
  if b:isDead() then break end
end
ctx.emit({kind = "end"})
