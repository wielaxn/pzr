-- context: menu
-- Rule W4: the measuring helper of item tooltips: padding, column widths, row heights, width growth, rounding of values.
local tip = ObjectTooltip.new()
tip:setMeasureOnly(true)
P.emit("font", { font = tostring(tip:getFont()), lineSpacing = tip:getLineSpacing(), measureOnly = tip:isMeasureOnly(), zeroWidth = getTextManager():MeasureStringX(tip:getFont(), "0"),
	wWidth = getTextManager():MeasureStringX(tip:getFont(), "W"), option = getCore():getOptionTooltipFont(), initialWidth = tip:getWidth(), initialHeight = tip:getHeight() })
local layout = tip:beginLayout()
layout:setMinLabelWidth(10)
local a = layout:addItem(); a:setLabel("Label A", 1, 1, 1, 1); a:setValue("12", 1, 1, 1, 1)
local b = layout:addItem(); b:setLabel("A much longer label than the others", 1, 1, 1, 1); b:setValueRight(5, true)
local c = layout:addItem(); c:setLabel("Two\nlines", 1, 1, 1, 1)
local d = layout:addItem(); d:setLabel("Progress", 1, 1, 1, 1); d:setProgress(0.5, 1, 0, 0, 1)
local e = layout:addItem(); e:setLabel("Float", 1, 1, 1, 1); e:setValueRightNoPlus(1.005)
local f = layout:addItem(); f:setLabel("Negative", 1, 1, 1, 1); f:setValueRight(-3, true)
local endY = layout:render(0, 0, tip)
local rows = {}
for i, it in ipairs({ a, b, c, d, e, f }) do it:calcSizes(); rows[#rows + 1] = i .. ":" .. tostring(it.labelWidth) .. "," .. tostring(it.valueWidth) .. "," .. tostring(it.valueWidthRight) .. "," .. tostring(it.progressWidth) .. "," .. tostring(it.height) end
P.emit("layout", { endY = endY, width = tip:getWidth(), rows = rows, valueE = tostring(e.value), valueB = tostring(b.value), valueF = tostring(f.value) })
tip:endLayout(layout)
local next = tip:beginLayout()
P.emit("pool_reuse", { sameObject = tostring(next == layout) })
tip:endLayout(next)
