-- context: menu
-- Rule T12b: children at or beyond the parent's draw-height cap are not rendered; hit test of the root with the cap.
local cnt = { a = 0, b = 0 }
local par = ISPanel:new(100, 100, 200, 200); par:initialise(); par:instantiate()
local a = ISPanel:new(0, 10, 50, 50); a:initialise(); a:instantiate()
local b = ISPanel:new(0, 120, 50, 50); b:initialise(); b:instantiate()
a.render = function() cnt.a = cnt.a + 1 end
b.render = function() cnt.b = cnt.b + 1 end
par:addChild(a); par:addChild(b); par:addToUIManager()
P.wait(3)
par.javaObject:setMaxDrawHeight(100)
cnt.a, cnt.b = 0, 0
P.wait(20)
P.emit("cap_100", { aRender = cnt.a, bRender = cnt.b, cap = par.javaObject:getMaxDrawHeight() })
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
moveTo(150, 250)   -- inside the 200 pixel rectangle (y 100 to 300) but below the cap (y 100 to 200)
local mx, my = getMouseX(), getMouseY()
P.emit("pointer", { x = mx, y = my, parIsMouseOver = par.javaObject:isMouseOver(), parIsPointOver = par.javaObject:isPointOver(mx, my), cap = 100 })
par.javaObject:clearMaxDrawHeight()
P.wait(2)
P.emit("pointer_no_cap", { parIsPointOver = par.javaObject:isPointOver(mx, my) })
par:removeFromUIManager()
P.wait(2)
