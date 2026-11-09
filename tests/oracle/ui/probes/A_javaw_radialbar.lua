-- context: menu
-- Rule V7: RadialProgressBar: clamping, no table render callbacks, octant drawing at several values (screenshots).
local calls = { pre = 0, ren = 0 }
local bar = ISRadialProgressBar:new(300, 200, 64, 64, "media/ui/Heart_On.png")
bar:initialise(); bar:instantiate()
bar.prerender = function() calls.pre = calls.pre + 1 end
bar.render = function() calls.ren = calls.ren + 1 end
bar:addToUIManager()
P.wait(3)
bar:setValue(2); local hi = bar:getValue()
bar:setValue(-1); local lo = bar:getValue()
P.emit("clamp", { high = hi, low = lo, hasTexture = tostring(bar:getTexture() ~= nil) })
for _, v in ipairs({ 0, 0.05, 0.125, 0.25, 0.5, 0.75, 0.9, 1 }) do
	bar:setValue(v); P.wait(3)
	P.shot("radialbar_" .. string.gsub(tostring(v), "%.", "_"))
end
P.emit("callbacks_in_20_frames_of_rendering", { prerender = calls.pre, render = calls.ren })
bar:removeFromUIManager()
P.wait(2)
