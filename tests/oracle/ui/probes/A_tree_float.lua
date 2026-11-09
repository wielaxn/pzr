-- context: menu
-- Rule T4: 32-bit float storage of x, y, width, height (the first run printed 0.1 for the float 0.1f; the text is compared here).
local e = UIElement.new({})
e:setX(0.1); e:setY(1e9 + 0.3); e:setWidth(16777217); e:setHeight(2.5)
P.emit("float", { x = string.format("%.17g", e:getX()), y = string.format("%.17g", e:getY()), w = string.format("%.17g", e:getWidth()), h = string.format("%.17g", e:getHeight()),
	xIsExactTenth = tostring(e:getX() == 0.1) })
