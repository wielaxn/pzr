-- pzr engine script (written for this project; not game material)
local al = ArrayList.new()
local st = Stack.new()
local methods = __classmetatables[ArrayList.class].__index
local old = methods.size
methods.size = function(self) return old(self) + 100 end
local hooked, other = al:size(), st:size()
methods.size = old
return hooked, other, al:size(),
	__classmetatables[Stack.class].__index.size ~= __classmetatables[ArrayList.class].__index.size,
	getmetatable(al) == __classmetatables[ArrayList.class]
