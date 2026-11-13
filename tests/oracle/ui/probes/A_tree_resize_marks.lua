-- context: menu
-- Rule T8: which calls leave an element "size changed" so that its onResize runs at the next update: a fresh element, a change followed by an anchor setter,
-- by ignoreWidthChange, by a silent change, and the size setters that store without marking.
local function made()
	local panel = ISPanel:new(10, 10, 100, 50)
	panel:initialise()
	panel:instantiate()
	panel.resizes = 0
	panel.onResize = function(self) self.resizes = self.resizes + 1 end
	return panel
end
local function run(label, change)
	local panel = made()
	panel:addToUIManager()
	P.wait(3)
	local before = panel.resizes
	change(panel.javaObject, panel)
	P.wait(3)
	P.emit(label, { resizes_after_creation = before, resizes_after_change = panel.resizes - before })
	panel:removeFromUIManager()
	P.wait(2)
end
run("set_width", function(j) j:setWidth(120) end)
run("set_width_then_anchor", function(j) j:setWidth(120) j:setAnchorTop(true) end)
run("set_width_then_ignore", function(j) j:setWidth(120) j:ignoreWidthChange() end)
run("set_width_then_silent_same", function(j) j:setWidth(120) j:setWidthSilent(120) end)
run("silent_only", function(j) j:setWidthSilent(130) end)
run("only_only", function(j) j:setWidthOnly(130) end)
run("set_height", function(j) j:setHeight(70) end)
run("anchor_only", function(j) j:setAnchorRight(true) end)
run("same_value", function(j) j:setWidth(100) end)
