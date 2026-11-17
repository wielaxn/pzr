-- context: world
-- What the engine answers the debug-mode health panel and the character screen ask for on a fresh character: the body parts' read-only members, the antibiotic strength,
-- and the HUD clock element. Run with `--debug`. Rows: `clock`, `reduce_infection`, `part_<index>`.
P.wait(60)
local function s(v) return tostring(v) end
local c = UIManager.getClock()
if c == nil then
	P.emit("clock", { present = false })
else
	P.emit("clock", {
		present = true, class = s(c), x = c:getX(), y = c:getY(), width = c:getWidth(), height = c:getHeight(),
		visible = s(c:isVisible()), dateVisible = s(c:isDateVisible()), reallyVisible = s(c:isReallyVisible()),
	})
end
local p = getSpecificPlayer(0)
P.emit("reduce_infection", { value = s(p:getReduceInfectionPower()), type = type(p:getReduceInfectionPower()) })
local parts = p:getBodyDamage():getBodyParts()
for i = 0, parts:size() - 1 do
	local b = parts:get(i)
	P.emit("part_" .. i, {
		type = s(b:getType()), plantain = s(b:getPlantainFactor()), comfrey = s(b:getComfreyFactor()), garlic = s(b:getGarlicFactor()),
		scratched = s(b:scratched()), cut = s(b:isCut()), bitten = s(b:bitten()), bleeding = s(b:bleeding()), deepWounded = s(b:deepWounded()),
		stitchTime = s(b:getStitchTime()), needBurnWash = s(b:isNeedBurnWash()), lastBurnWash = s(b:getLastTimeBurnWash()),
		bandageType = s(b:getBandageType()), splintItem = s(b:getSplintItem()), health = s(b:getHealth()), stiffness = s(b:getStiffness()),
		woundInfection = s(b:getWoundInfectionLevel()), bandageLife = s(b:getBandageLife()),
	})
end
P.done()
