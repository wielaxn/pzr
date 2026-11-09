-- context: menu
-- Rule V8: VehicleGauge needle: sizes from the texture, value clamp above, needle for several values (screenshots).
local tex = getTexture("media/ui/Heart_On.png")
local g = ISVehicleGauge:new(300, 200, tex, 8, 8, 180, 0)
g:initialise(); g:instantiate(); g:setNeedleWidth(20)
g:addToUIManager()
P.wait(3)
P.emit("size", { w = g:getWidth(), h = g:getHeight(), texW = tex:getWidth(), texH = tex:getHeight() })
for _, v in ipairs({ 0, 0.25, 0.5, 1, 1.5, -0.5 }) do
	g:setValue(v); P.wait(3)
	P.shot("gauge_180_to_0_value_" .. string.gsub(tostring(v), "[%.%-]", "_"))
end
g:removeFromUIManager()
local g2 = ISVehicleGauge:new(500, 200, tex, 8, 8, 0, 180)
g2:initialise(); g2:instantiate(); g2:setNeedleWidth(20); g2:addToUIManager()
P.wait(3)
for _, v in ipairs({ 0, 0.5, 1 }) do g2:setValue(v); P.wait(3); P.shot("gauge_0_to_180_value_" .. string.gsub(tostring(v), "%.", "_")) end
g2:removeFromUIManager()
P.wait(2)
