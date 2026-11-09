-- context: world
-- Rule V5: NewHealthPanel damage status string at the player's current health; panel starts invisible.
P.wait(30)
local pl = getPlayer()
local panel = ISNewHealthPanel:new(100, 100, pl)
panel:initialise(); panel:instantiate()
P.emit("panel", { visible = panel.javaObject:isVisible(), health = pl:getBodyDamage():getHealth(), status = panel.javaObject:getDamageStatusString(), w = panel.javaObject:getWidth(), h = panel.javaObject:getHeight() })
panel.javaObject:SetCharacter(pl)
P.emit("after_set_character", { status = panel.javaObject:getDamageStatusString() })
for _, h in ipairs({ 99, 95, 90, 85, 80, 75, 70, 65, 60, 55, 50, 45, 40, 30, 20, 15, 10, 5, 1 }) do
	pl:getBodyDamage():RestoreToFullHealth(); pl:getBodyDamage():ReduceGeneralHealth(100 - h); P.wait(2)
	P.emit("health_" .. h, { health = pl:getBodyDamage():getHealth(), status = panel.javaObject:getDamageStatusString() })
end
pl:getBodyDamage():RestoreToFullHealth()
