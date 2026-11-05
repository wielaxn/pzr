-- Lua-Java bridge probe 8: static field value kinds, events, Lua values passed into Java, callbacks. Written for this project.
-- 1. what a static field looks like in Lua, by class
local kinds, examples, nclass = {}, {}, 0
for name, tbl in pairs(_G) do
    if type(tbl) == "table" and rawget(tbl, "class") ~= nil and type(rawget(tbl, "class")) == "userdata" then
        nclass = nclass + 1
        for k, v in pairs(tbl) do
            if k ~= "class" then
                local t = type(v)
                local label = t
                if t == "userdata" then
                    local s = tostring(v)
                    if s:match("^%-?%d+$") then label = "userdata(integer-like)"
                    elseif s:match("^%-?[%d%.]+E?%-?%d*$") then label = "userdata(decimal-like)"
                    else label = "userdata(other)" end
                end
                kinds[label] = (kinds[label] or 0) + 1
                if t ~= "function" and (not examples[label] or #examples[label] < 4) then
                    examples[label] = examples[label] or {}
                    table.insert(examples[label], tostring(name) .. "." .. tostring(k) .. "=" .. tostring(v))
                end
            end
        end
    end
end
emit("class tables in _G: " .. nclass)
for label, n in pairs(kinds) do emit("static member kind " .. label .. ": " .. n .. " e.g. " .. table.concat(examples[label] or {}, " ; ")) end
-- 2. events: Java -> Lua conversions and errors in handlers
T("AddEvent", function() LuaEventManager.AddEvent("OnPzrBridge") return "added" end)
local seen = {}
T("Add handler 1", function() Events.OnPzrBridge.Add(function(a, b, c, d, e, f)
    seen[#seen + 1] = "h1:" .. type(a) .. "=" .. tostring(a) .. "," .. type(b) .. "=" .. tostring(b) .. "," .. type(c) .. "," .. type(d) .. "," .. type(e) .. "," .. type(f)
end) return "ok" end)
T("Add erroring handler 2", function() Events.OnPzrBridge.Add(function() seen[#seen + 1] = "h2 runs" error("boom from handler 2") end) return "ok" end)
T("Add handler 3", function() Events.OnPzrBridge.Add(function() seen[#seen + 1] = "h3 runs" end) return "ok" end)
T("triggerEvent", function() triggerEvent("OnPzrBridge", 1, "s", nil, {}, ArrayList.new(), true) return #seen end)
for i, s in ipairs(seen) do emit("event seen " .. i .. ": " .. s) end
T("triggerEvent returns", function() return triggerEvent("OnPzrBridge", 1) end)
T("handler count via Events table", function() return type(Events.OnPzrBridge), type(Events.OnPzrBridge.Add), type(Events.OnPzrBridge.Remove) end)
T("Events.NoSuchEvent", function() return Events.NoSuchEvent end)
T("Events.NoSuchEvent.Add", function() return Events.NoSuchEvent.Add(function() end) end)
-- 3. Lua values passed into Java
local al = ArrayList.new()
T("al:addAll(table)", function() return al:addAll({ 1, 2 }) end)
T("al:addAll(nil)", function() return al:addAll(nil) end)
T("al:addAll(5)", function() return al:addAll(5) end)
T("al:add(function)", function() al:add(function() return 1 end) return type(al:get(0)) end)
T("al:forEach(function)", function() local n = 0 al:add("a") al:forEach(function(x) n = n + 1 end) return n end)
T("al:removeIf(function)", function() return al:removeIf(function(x) return true end) end)
T("al:sort(nil)", function() local l = ArrayList.new() l:add(3) l:add(1) l:sort(nil) return l:toString() end)
T("al:sort(function)", function() local l = ArrayList.new() l:add(3) l:add(1) l:sort(function(a, b) return a < b and -1 or 1 end) return l:toString() end)
T("al:add(userdata of other class)", function() local l = ArrayList.new() l:add(Vector2.new(1, 2)) return l:get(0) end)
T("al:contains(userdata)", function() local v = Vector2.new(1, 2) local l = ArrayList.new() l:add(v) return l:contains(v), l:contains(Vector2.new(1, 2)) end)
T("passing wrong userdata class", function() local v = Vector2.new(1, 2) return v:add(ArrayList.new()) end)
T("passing right userdata class", function() local v = Vector2.new(1, 2) return v:add(Vector2.new(1, 1)) end)
T("passing subclass userdata", function() local l = LinkedList.new() l:add("x") local a = ArrayList.new() return a:addAll(l) end)
T("passing int-typed userdata (Integer.MAX_VALUE) to float param", function() local v = Vector2.new(1, 2) v:setX(Integer.MAX_VALUE) return v:getX() end)
T("passing enum to wrong param", function() return Math.abs(IsoDirections.N) end)
-- 4. conversions of Java numbers returned
T("list of Integer returned", function() local l = ArrayList.new() l:add(Integer.valueOf(7)) return type(l:get(0)), l:get(0) end)
T("Long.valueOf big", function() return Long.valueOf(2^53) end)
T("float returned precision", function() return Vector2.new(16777217, 0.3):getX(), Vector2.new(16777217, 0.3):getY() end)
T("double precision kept", function() return Math.sqrt(2) == 1.4142135623730951 end)
T("returning byte/short? Integer.valueOf", function() return Integer.valueOf(300):byteValue() end)
T("Integer:shortValue", function() return Integer.valueOf(70000):shortValue() end)
T("Integer.valueOf(1):intValue", function() return Integer.valueOf(1):intValue() end)
T("Integer.valueOf(1):getClass", function() return Integer.valueOf(1):getClass() end)
T("5:getClass()", function() return (5):getClass() end)
T("number method call", function() local n = 5 return n:getClass() end)
T("string method call (Lua string lib)", function() local s = "abc" return s:upper(), s:len() end)
T("string:getClass()", function() local s = "abc" return s:getClass() end)
T("string:length()", function() local s = "abc" return s:length() end)
T("true:getClass", function() local b = true return b:getClass() end)
T("table:getClass", function() local t = {} return t:getClass() end)
T("table class", function() return ({}).class end)
T("nil:foo()", function() local n = nil return n:foo() end)
T("nil.foo", function() local n = nil return n.foo end)
T("nil.foo = 1", function() local n = nil n.foo = 1 return "ok" end)
T("nilfield:call", function() local t = {} return t.a.b end)
T("call nil global", function() return undefined_function_xyz() end)
T("call method on number", function() local n = 5 return n:foo() end)
T("call method on string unknown", function() local s = "abc" return s:foo() end)
T("al:get(0):nosuch() on string", function() local l = ArrayList.new() l:add("s") return l:get(0):nosuch() end)
T("a Java obj compare to number", function() return ArrayList.new() == 5 end)
T("Java obj as condition", function() local x = ArrayList.new() if x then return "truthy" end return "falsy" end)
T("two userdata ==", function() local a = ArrayList.new() local b = a return a == b, rawequal(a, b) end)
T("equal Java objects ==", function() local a, b = Vector2.new(1, 2), Vector2.new(1, 2) return a == b, a:equals(b) end)
T("same Java obj returned twice ==", function() local l = ArrayList.new() local v = Vector2.new(1, 2) l:add(v) return l:get(0) == l:get(0), l:get(0) == v end)
T("userdata as table key", function() local k = ArrayList.new() local t = {} t[k] = 1 return t[k] end)
T("same Java object from getter as key", function() local l = ArrayList.new() local v = Vector2.new(1, 2) l:add(v) local t = {} t[l:get(0)] = "x" return t[v] end)
T("type() of Java objects", function() return type(ArrayList.new()), type(IsoDirections.N), type(Integer.MAX_VALUE) end)
T("tostring of nil result", function() return tostring(ArrayList.new():get(0)) end)
