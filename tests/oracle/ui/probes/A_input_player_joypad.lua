-- context: world
-- Rule J21: getJoypadBind and the ignore-context-key flag of the first player.
P.wait(30)
local p = getPlayer()
P.emit("start", { joypadBind = p:getJoypadBind(), ignoreContext = tostring(p:isIgnoreContextKey()) })
p:setIgnoreContextKey(true)
P.emit("set_true", { ignoreContext = tostring(p:isIgnoreContextKey()) })
p:setIgnoreContextKey(false)
P.emit("set_false", { ignoreContext = tostring(p:isIgnoreContextKey()) })
