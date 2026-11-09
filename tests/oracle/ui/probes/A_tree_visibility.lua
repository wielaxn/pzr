-- context: menu
-- Rules T10, T11, T12: hidden and disabled elements: draw, update, children, isReallyVisible.
local cnt = {}
local function counter(name) return function() cnt[name] = (cnt[name] or 0) + 1 end end
local par = ISPanel:new(100, 100, 200, 100); par:initialise(); par:instantiate()
local kid = ISPanel:new(10, 10, 50, 50); kid:initialise(); kid:instantiate()
par.update = counter("par_update"); par.render = counter("par_render")
kid.update = counter("kid_update"); kid.render = counter("kid_render")
par:addChild(kid)
local function run(tag)
	cnt = {}
	P.wait(40)
	P.emit(tag, { par_update = cnt.par_update or 0, par_render = cnt.par_render or 0, kid_update = cnt.kid_update or 0, kid_render = cnt.kid_render or 0,
		parReal = par.javaObject:isReallyVisible(), kidReal = kid.javaObject:isReallyVisible(), kidVisible = kid.javaObject:isVisible() })
end
P.emit("before_add", { parReal = par.javaObject:isReallyVisible(), kidReal = kid.javaObject:isReallyVisible() })
par:addToUIManager()
P.emit("same_frame_after_add", { parReal = par.javaObject:isReallyVisible() })
P.wait(2)
run("visible")
par.javaObject:setVisible(false)
run("parent_hidden")
par.javaObject:setVisible(true); par.javaObject:setEnabled(false)
run("parent_disabled")
par.javaObject:setEnabled(true); kid.javaObject:setVisible(false)
run("child_hidden")
kid.javaObject:setVisible(true)
par:removeFromUIManager()
P.wait(2)
P.emit("after_remove", { parReal = par.javaObject:isReallyVisible() })
