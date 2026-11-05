-- Lua-Java bridge probe 3: method-table sharing between a class and its parent, replacing a method. Written for this project.
local function byName(name)
    for k, v in pairs(__classmetatables) do if tostring(k) == name then return v end end
end
local mtLL = byName("class java.util.LinkedList")
local st = LinkedList.new()
T("push/size", function() st:add("x") return st:size() end)
-- replace LinkedList.size
local origS = mtLL.__index.size
T("replace LinkedList.size", function() mtLL.__index.size = function(self) return 777 end return "replaced" end)
T("stack:size() after LinkedList replaced", function() return st:size() end)
T("existing object sees replacement; call via function field", function() return st.size(st) end)
mtLL.__index.size = origS
T("stack:size restored", function() return st:size() end)
-- hook wrapper pattern
local origGet = mtLL.__index.get
T("wrapper pattern", function()
    mtLL.__index.get = function(self, i) local r = origGet(self, i) return "wrapped:" .. tostring(r) end
    return st:get(0)
end)
mtLL.__index.get = origGet
T("restored", function() return st:get(0) end)
-- hook not seen by Java: toString of the list calls elements, size() hook should not matter for Java code
T("Java does not see hook", function()
    mtLL.__index.size = function(self) return 99 end
    local s = st:toString()
    local sz = st:size()
    mtLL.__index.size = origS
    return s, sz
end)
T("Java side: addAll(st) uses hooked size?", function()
    mtLL.__index.size = function(self) return 99 end
    local al = ArrayList.new()
    al:addAll(st)
    local n = al:size()
    mtLL.__index.size = origS
    return n
end)
-- add a brand new method
T("add new key", function() mtLL.__index.myMethod = function(self) return "mine" end return st:myMethod() end)
mtLL.__index.myMethod = nil
T("removed", function() return st.myMethod end)
-- delete an existing method
T("delete LinkedList.size", function() mtLL.__index.size = nil return st:size() end)
mtLL.__index.size = origS
-- replace the metatable's __index with a different table
T("replace __index table", function()
    local saved = mtLL.__index
    mtLL.__index = { size = function() return 5 end }
    local r = st:size()
    local r2 = st.get
    mtLL.__index = saved
    return r, r2
end)
T("replace __index with function", function()
    local saved = mtLL.__index
    mtLL.__index = function(obj, key) return function() return "via fn:" .. tostring(key) end end
    local r = st:size()
    mtLL.__index = saved
    return r
end)
T("set __tostring", function() mtLL.__tostring = function() return "custom" end local r = tostring(st) mtLL.__tostring = nil return r end)
T("set __eq", function() local st2 = LinkedList.new() mtLL.__eq = function() return true end local r = (st == st2) mtLL.__eq = nil return r end)
T("set __len", function() mtLL.__len = function() return 3 end local r = #st mtLL.__len = nil return r end)
T("set __add", function() mtLL.__add = function(a, b) return "added" end local r = st + 1 mtLL.__add = nil return r end)
T("set __call", function() mtLL.__call = function(a, b) return "called" end local r = st() mtLL.__call = nil return r end)
T("set __newindex", function() mtLL.__newindex = function(o, k, v) return end st.foo = 1 mtLL.__newindex = nil return "no error" end)
T("set __concat", function() mtLL.__concat = function(a, b) return "cat" end local r = st .. "x" mtLL.__concat = nil return r end)
T("set __lt", function() mtLL.__lt = function(a, b) return true end local r = st < st mtLL.__lt = nil return r end)
-- items: a Lua-visible class hierarchy from the game
local item
T("instanceItem Base.Axe", function() item = instanceItem("Base.Axe") return item end)
local item2
T("instanceItem Base.Apple", function() item2 = instanceItem("Base.Apple") return item2 end)
T("getFullType axe", function() return item:getFullType() end)
T("axe class", function() return item:getClass() end)
T("apple class", function() return item2:getClass() end)
local mtItem = __classmetatables[InventoryItem.class]
local mtAxe = getmetatable(item)
local mtApple = getmetatable(item2)
T("mtItem found, mtAxe == mtItem", function() return mtItem ~= nil, mtAxe == mtItem end)
T("axe getName same function as InventoryItem getName", function() return mtAxe.__index.getName == mtItem.__index.getName end)
T("apple getName same function as InventoryItem getName", function() return mtApple.__index.getName == mtItem.__index.getName end)
T("axe vs apple tables equal", function() return mtAxe.__index == mtApple.__index end)
T("axe table count vs item table count", function() local a, b = 0, 0 for _ in pairs(mtAxe.__index) do a = a + 1 end for _ in pairs(mtItem.__index) do b = b + 1 end return a, b end)
local origName = mtItem.__index.getName
T("replace InventoryItem.getName", function() mtItem.__index.getName = function(self) return "hooked" end return item:getName(), item2:getName() end)
mtItem.__index.getName = origName
T("restored", function() return item:getName(), item2:getName() end)
local mtWeapon = __classmetatables[HandWeapon.class]
local mtFood = __classmetatables[Food.class]
T("HandWeapon mt found", function() return mtWeapon ~= nil, mtFood ~= nil end)
T("mtAxe == mtWeapon", function() return mtAxe == mtWeapon end)
T("mtApple == mtFood", function() return mtApple == mtFood end)
T("Weapon.getName == Item.getName", function() return mtWeapon.__index.getName == mtItem.__index.getName end)
local origWN = mtWeapon.__index.getName
T("replace HandWeapon.getName", function() mtWeapon.__index.getName = function(self) return "hooked-weapon" end return item:getName(), item2:getName() end)
mtWeapon.__index.getName = origWN
T("replace InventoryItem.getName while subclass table separate", function()
    mtItem.__index.getName = function(self) return "hooked-base" end
    local a, b = item:getName(), item2:getName()
    mtItem.__index.getName = origName
    return a, b
end)
