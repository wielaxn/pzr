-- S1 probe 1: container operations as the shipped Lua sees them (add, remove, find, count, order, flags, where an item is).
-- Server script (tools/oracle/sim.py --script ... --bot); receives ctx; emits one JSON line per observation. Item ids are random,
-- so lines never carry an id: items are named by full type and by position in the list.
-- The same file must run on our host with the same lines (tests/oracle/items/check_s1.py compares them).
local ctx = ...
local function ty(x) if x == nil then return "nil" end local ok, v = pcall(function() return x:getFullType() end) if ok and v then return v end return tostring(x) end
local function list(c) local t = {} local it = c:getItems() for i = 0, it:size() - 1 do t[#t + 1] = ty(it:get(i)) end return table.concat(t, ",") end
local function arr(a) if a == nil then return "nil" end local t = {} for i = 0, a:size() - 1 do t[#t + 1] = ty(a:get(i)) end return table.concat(t, ",") end
local function B(b) return b and "t" or "f" end
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local function try(tag, fn) local ok, v = pcall(fn) if ok then E(tag, {v = tostring(v)}) else E(tag, {err = tostring(v):sub(1, 80)}) end end

local bot = ctx.player()
local function fresh(dx) return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + (dx or 3), bot:getY(), 0) end

do local ok, err = pcall(function()
-- 1. adding by type text
local c = ItemContainer.new()
try("add.byfull", function() local r = c:AddItem("Base.Apple") return ty(r) .. " n=" .. c:getItems():size() end)
try("add.byshort", function() local r = c:AddItem("Apple") return ty(r) .. " n=" .. c:getItems():size() end)
try("add.lowercase", function() local r = c:AddItem("base.apple") return ty(r) .. " n=" .. c:getItems():size() end)
try("add.unknown", function() local r = c:AddItem("Base.NoSuchThing") return ty(r) .. " n=" .. c:getItems():size() end)
try("add.nil", function() local r = c:AddItem(nil) return ty(r) .. " n=" .. c:getItems():size() end)
try("add.emptytext", function() local r = c:AddItem("") return ty(r) .. " n=" .. c:getItems():size() end)
try("add.emptysuffix", function() local r = c:AddItem("Base.WaterBottleEmpty") return ty(r) .. " n=" .. c:getItems():size() end)
E("add.flags", {drawDirty = B(c:isDrawDirty()), dirty = B(c:isDirty())})
local c2 = ItemContainer.new()
E("flags.fresh", {drawDirty = B(c2:isDrawDirty()), dirty = B(c2:isDirty()), type = tostring(c2:getType()), cap = c2:getCapacity(), empty = B(c2:isEmpty()), parent = tostring(c2:getParent()), item = tostring(c2:getContainingItem()), square = tostring(c2:getSourceGrid())})
c2:setDrawDirty(false) c2:AddItem("Base.Apple")
E("flags.afteradd", {drawDirty = B(c2:isDrawDirty()), dirty = B(c2:isDirty())})
c2:setDrawDirty(false) c2:setDirty(false) c2:Remove(c2:getItems():get(0))
E("flags.afterremove", {drawDirty = B(c2:isDrawDirty()), dirty = B(c2:isDirty())})

end) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end
do local ok, err = pcall(function()
-- 2. adding an item object: moves it, double add, add into itself, add into a descendant
local a, b = ItemContainer.new(), ItemContainer.new()
local item = instanceItem("Base.Hammer")
E("obj.fresh", {container = tostring(item:getContainer()), hasid = B(item:getID() > 0)})
local r = a:AddItem(item)
E("obj.add", {same = B(r == item), n = a:getItems():size(), container_is_a = B(item:getContainer() == a)})
local r2 = a:AddItem(item)
E("obj.addtwice", {same = B(r2 == item), n = a:getItems():size()})
local r3 = b:AddItem(item)
E("obj.move", {same = B(r3 == item), na = a:getItems():size(), nb = b:getItems():size(), in_b = B(item:getContainer() == b), a_has = B(a:contains(item))})
local bag = instanceItem("Base.Bag_Schoolbag")
local bagc = bag:getInventory()
E("obj.bag", {type = tostring(bagc:getType()), cap = bagc:getCapacity(), item_is_bag = B(bagc:getContainingItem() == bag), parent = tostring(bagc:getParent())})
try("obj.addbagintoself", function() local x = bagc:AddItem(bag) return ty(x) .. " n=" .. bagc:getItems():size() end)
local bag2 = instanceItem("Base.Bag_Schoolbag")
bagc:AddItem(bag2)
try("obj.addancestorintochild", function() local x = bag2:getInventory():AddItem(bag) return ty(x) .. " n=" .. bag2:getInventory():getItems():size() end)
E("obj.nesting", {outer_of_inner = B(bag2:getInventory():getOutermostContainer() == bagc), contains_recursive = B(bagc:containsRecursive(bag2)), inside = B(bagc:isInside(bag2))})

end) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end
do local ok, err = pcall(function()
-- 3. AddItems and the counts
local d = ItemContainer.new()
try("addn.type", function() local r = d:AddItems("Base.Nails", 5) return r:size() .. " n=" .. d:getItems():size() end)
try("addn.item", function() local r = d:AddItems(instanceItem("Base.Nails"), 3) return r:size() .. " n=" .. d:getItems():size() end)
E("count", {type = d:getCountType("Base.Nails"), type_short = d:getCountType("Nails"), itemcount = d:getItemCount("Base.Nails"), number = d:getNumberOfItem("Nails"), num_full = d:getNumberOfItem("Base.Nails")})

end) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end
do local ok, err = pcall(function()
-- 4. removing
local e = ItemContainer.new()
local h1, h2 = instanceItem("Base.Hammer"), instanceItem("Base.Hammer")
e:AddItem(h1) e:AddItem("Base.Apple") e:AddItem(h2)
e:Remove(h1)
E("rem.item", {list = list(e), h1_container = tostring(h1:getContainer()), has = B(e:contains(h1))})
e:Remove(h1)
E("rem.again", {list = list(e)})
local cl = instanceItem("Base.Candle")
e:AddItem(cl)
local before = cl:getCurrentUses()
e:Remove("Candle")
E("rem.drainable_by_type", {uses_before = before, uses_after = cl:getCurrentUses(), still_listed = B(e:contains(cl)), container_link = tostring(cl:getContainer()), list = list(e)})
e:Remove("Hammer")
E("rem.type_short", {list = list(e)})
e:Remove("Base.Apple")
E("rem.type_full", {list = list(e)})
local f = ItemContainer.new()
for i = 1, 5 do f:AddItem("Base.Nails") end f:AddItem("Base.Apple")
local ra = f:RemoveAll("Nails", 2)
E("rem.all_count", {removed = ra:size(), left = list(f)})
local rb = f:RemoveAll("Base.Nails")
E("rem.all", {removed = rb:size(), left = list(f)})
f:AddItem("Base.Apple") f:AddItem("Base.Hammer")
try("rem.oneof", function() local x = f:RemoveOneOf("Apple", false) return ty(x) .. " left=" .. list(f) end)
try("rem.dorem", function() local x = f:getItems():get(0) f:DoRemoveItem(x) return ty(x) .. " left=" .. list(f) .. " link=" .. tostring(x:getContainer()) end)
f:AddItem("Base.Apple") f:AddItem("Base.Apple")
f:clear()
E("rem.clear", {n = f:getItems():size(), empty = B(f:isEmpty())})
f:AddItem("Base.Apple")
f:removeAllItems()
E("rem.removeall", {n = f:getItems():size()})

end) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end
do local ok, err = pcall(function()
-- 5. finding: types, tags, categories, recursion, order
local g = ItemContainer.new()
local sb = instanceItem("Base.Bag_Schoolbag")
g:AddItem("Base.Apple") g:AddItem(sb) g:AddItem("Base.Hammer") g:AddItem("Base.Apple")
sb:getInventory():AddItem("Base.Hammer") sb:getInventory():AddItem("Base.Apple") sb:getInventory():AddItem("Base.Axe")
local inner = instanceItem("Base.Bag_Schoolbag") sb:getInventory():AddItem(inner) inner:getInventory():AddItem("Base.Apple")
E("find.order", {list = list(g)})
E("find.contains", {full = B(g:contains("Base.Apple")), short = B(g:contains("Apple")), missing = B(g:contains("Base.Nope")), inbag_plain = B(g:contains("Base.Axe")), inbag_doinv = B(g:contains("Base.Axe", true)), type = B(g:containsType("Apple")), recurse = B(g:containsTypeRecurse("Axe")), nodoinv = B(g:contains("Base.Axe", false))})
E("find.first", {first = ty(g:getFirstType("Apple")), recurse = ty(g:getFirstTypeRecurse("Axe")), recurse_missing = ty(g:getFirstTypeRecurse("Nope")), findandreturn = ty(g:FindAndReturn("Apple")), find = ty(g:Find("Hammer")), fullname = ty(g:getFirstType("Base.Apple"))})
E("find.all", {all_apple = arr(g:getAllType("Apple")), all_apple_recurse = arr(g:getAllTypeRecurse("Apple")), findall = arr(g:FindAll("Apple")), fromtype = arr(g:getItemsFromType("Apple")), fromfull = arr(g:getItemsFromFullType("Base.Apple")), fromtype_inv = arr(g:getItemsFromType("Apple", true)), cat_food = arr(g:getItemsFromCategory("Food"))})
E("find.counts", {count_type = g:getCountType("Apple"), count_recurse = g:getCountTypeRecurse("Apple"), itemcount = g:getItemCount("Base.Apple"), itemcount_bags = g:getItemCount("Base.Apple", true), recurse = g:getItemCountRecurse("Base.Apple"), numberof = g:getNumberOfItem("Base.Apple"), numberof_deep = g:getNumberOfItem("Base.Apple", false, true)})
E("find.some", {some2 = arr(g:getSomeType("Apple", 2)), some_recurse3 = arr(g:getSomeTypeRecurse("Apple", 3))})
try("find.category", function() return ty(g:getFirstCategory("Container")) .. " | " .. ty(g:getFirstCategoryRecurse("Weapon")) .. " | " .. arr(g:getAllCategory("Weapon")) .. " | " .. arr(g:getAllCategoryRecurse("Weapon", ArrayList.new())) end)
local hm = instanceItem("Base.Hammer") hm:setCondition(3)
local hm2 = instanceItem("Base.Hammer") hm2:setCondition(0)
local hm3 = instanceItem("Base.Hammer") hm3:setCondition(7)
local h = ItemContainer.new() h:AddItem(hm) h:AddItem(hm2) h:AddItem(hm3)
try("find.condition", function() return (h:getBestCondition("Hammer") == hm3 and "hm3" or "other") .. " " .. B(h:contains("Base.Hammer", false, true)) .. " " .. ty(h:getItemFromType("Hammer", true, false)) end)
local only_broken = ItemContainer.new() only_broken:AddItem(hm2)
try("find.broken", function() return B(only_broken:contains("Base.Hammer", false)) .. " " .. B(only_broken:contains("Base.Hammer", false, true)) .. " " .. ty(only_broken:findItem("Base.Hammer", false, true)) end)
try("find.tag", function() return B(g:containsTag(ItemTag.KEY_RING)) .. " " .. g:getCountTag(ItemTag.KEY_RING) end)

end) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end
do local ok, err = pcall(function()
-- 6. where an item is, as the character's inventory sees it
local p = fresh(3)
local inv = p:getInventory()
local it = instanceItem("Base.Apple")
inv:AddItem(it)
local pbag = instanceItem("Base.Bag_Schoolbag") inv:AddItem(pbag)
local ins = instanceItem("Base.Hammer") pbag:getInventory():AddItem(ins)
E("where.player", {inv_type = tostring(inv:getType()), inv_parent_is_player = B(inv:getParent() == p), inv_cap = inv:getCapacity(), char = B(inv:getCharacter() == p), maxw = inv:getMaxWeight(), is_in_char = B(inv:isInCharacterInventory(p)), bag_in_char = B(pbag:getInventory():isInCharacterInventory(p)), outermost = B(pbag:getInventory():getOutermostContainer() == inv), containing = B(pbag:getInventory():getContainingItem() == pbag), item_outer = B(ins:getOutermostContainer() == inv), item_container_is_bag = B(ins:getContainer() == pbag:getInventory())})
local free = ItemContainer.new()
E("where.free", {maxw = free:getMaxWeight(), is_in_char = B(free:isInCharacterInventory(p)), char = tostring(free:getCharacter()), outermost = B(free:getOutermostContainer() == free)})
try("where.settype", function() free:setType("crate") return free:getType() .. " " .. B(free:isFridge()) end)
try("where.setcap", function() free:setCapacity(77) return free:getCapacity() .. " " .. free:getEffectiveCapacity(p) .. " " .. free:getMaxWeight() end)
E("where.item", {worn = B(it:isEquipped()), uses = tostring(it.getCurrentUses ~= nil), name = it:getName(), job = tostring(it:getJobDelta())})

-- 7. id lookups
local id = it:getID()
E("id.lookup", {byid = B(inv:getItemWithID(id) == it), byid_deep = B(inv:getItemWithIDRecursiv(ins:getID()) == ins), shallow_miss = B(inv:getItemWithID(ins:getID()) == nil), contains_id = B(inv:containsID(id)), removeid = B(inv:removeItemWithID(id)), after = list(inv)})

end) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end
do local ok, err = pcall(function()
-- 8. a character's own inventory: removing an item that is in a hand
local q = fresh(5)
local bat = instanceItem("Base.BaseballBat") q:getInventory():AddItem(bat) q:setPrimaryHandItem(bat)
q:getInventory():Remove(bat)
E("rem.handitem", {primary = tostring(q:getPrimaryHandItem()), n = q:getInventory():getItems():size()})
local bat2 = instanceItem("Base.BaseballBat") q:getInventory():AddItem(bat2) q:setPrimaryHandItem(bat2)
q:getInventory():DoRemoveItem(bat2)
E("rem.handitem_do", {primary = ty(q:getPrimaryHandItem()), n = q:getInventory():getItems():size()})
local worn = instanceItem("Base.Tshirt_DefaultTEXTURE_TINT") q:getInventory():AddItem(worn) q:setWornItem(worn:getBodyLocation(), worn)
q:getInventory():Remove(worn)
E("rem.wornitem", {worn_count = q:getWornItems():size(), still_worn = B(q:isEquipped(worn))})

end) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end
do local ok, err = pcall(function()
-- 8b. weights set on items: which kinds obey setActualWeight
local pw = fresh(6)
for _, t in ipairs({"Base.Nails", "Base.Plank", "Base.Hammer", "Base.Apple", "Base.Bag_Schoolbag", "Base.Tshirt_DefaultTEXTURE_TINT"}) do
  local x = instanceItem(t) local before = x:getActualWeight() x:setActualWeight(7) pw:getInventory():AddItem(x)
  E("weight.set", {item = t, before = before, after = x:getActualWeight(), unequipped = x:getUnequippedWeight(), script = x:getWeight()})
end
E("weight.player", {capacity_weight = pw:getInventory():getCapacityWeight(), inventory_weight = pw:getInventoryWeight(), maxw = pw:getMaxWeight()})
-- 8c. container constructors
local fl3 = ItemContainer.new("floor", nil, nil)
E("ctor.floor", {type = fl3:getType(), cap = fl3:getCapacity(), eff = fl3:getEffectiveCapacity(pw), maxw = fl3:getMaxWeight(), explored = B(fl3:isExplored()), parent = tostring(fl3:getParent())})
local kc = ItemContainer.new("kitchen", pw:getCurrentSquare(), pw)
E("ctor.named", {type = kc:getType(), cap = kc:getCapacity(), parent_is_player = B(kc:getParent() == pw), square = B(kc:getSourceGrid() ~= nil)})
-- 9. string.sort as the inventory pane's comparator uses it
local function ss(a, b) local ok, v = pcall(function() return string.sort(a, b) end) return ok and tostring(v) or "err" end
E("string.sort", {ab = ss("a", "b"), ba = ss("b", "a"), eq = ss("a", "a"), upper_lower = ss("B", "a"), lower_upper = ss("a", "B"), accent = ss("\195\169", "z"), prefix = ss("ab", "abc"), empty = ss("", "a")})
end) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end

-- 10. food ages when it moves between containers (the move settles the time spent in the old place)
do local ok, err = pcall(function()
  local gt = getGameTime()
  local function at(nights) gt:setNightsSurvived(nights) gt:setTimeOfDay(10.0) end
  local function age(f) return string.format("%.4f", f:getAge()) end
  at(2)
  local box, fridge = ItemContainer.new(), ItemContainer.new()
  fridge:setType("fridge")
  local f1 = instanceItem("Base.Apple") box:AddItem(f1)
  at(3) -- one day later: nothing has asked the apple to age yet
  E("age.untouched", {age = age(f1)})
  box:Remove(f1)
  E("age.after_remove_from_box", {age = age(f1)})
  local f2 = instanceItem("Base.Apple") box:AddItem(f2)
  at(4)
  fridge:AddItem(f2)
  E("age.moved_box_to_fridge", {age = age(f2), container_is_fridge = B(f2:getContainer() == fridge)})
  at(6)
  fridge:Remove(f2)
  E("age.removed_from_fridge_two_days", {age = age(f2)})
  local f3 = instanceItem("Base.Apple")
  at(7)
  box:AddItem(f3)
  E("age.item_waited_loose_then_added", {age = age(f3)})
  local f4 = fridge:AddItem("Base.Apple")
  at(9)
  E("age.addstring_to_fridge_untouched", {age = age(f4)})
  f4:updateAge()
  E("age.addstring_to_fridge_updated", {age = age(f4)})
  at(2)
end) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end

-- 11. removing a food, a drainable and a plain item by type text; predicate finders with a counting function
do local ok, err = pcall(function()
  local function state(c, items) local t = {} for _, it in ipairs(items) do t[#t + 1] = ty(it) .. ":" .. tostring(it:getCurrentUses()) .. ":" .. B(c:contains(it)) .. ":" .. tostring(it:getContainer() == c) end return table.concat(t, " ") end
  for _, call in ipairs({"Remove", "RemoveOneOf", "RemoveOneOfDeep"}) do
    local c = ItemContainer.new()
    local apple, candle, hammer = instanceItem("Base.Apple"), instanceItem("Base.Candle"), instanceItem("Base.Hammer")
    c:AddItem(apple) c:AddItem(candle) c:AddItem(hammer)
    for _, text in ipairs({"Apple", "Candle", "Hammer"}) do
      pcall(function() if call == "Remove" then c:Remove(text) elseif call == "RemoveOneOf" then c:RemoveOneOf(text) else c:RemoveOneOf(text, true) end end)
    end
    E("rem.bytext." .. call, {state = state(c, {apple, candle, hammer}), list = (function() local t = {} for i = 0, c:getItems():size() - 1 do t[#t + 1] = ty(c:getItems():get(i)) end return table.concat(t, ",") end)()})
  end
  local c = ItemContainer.new()
  local sb = instanceItem("Base.Bag_Schoolbag") c:AddItem("Base.Hammer") c:AddItem(sb) c:AddItem("Base.Apple") sb:getInventory():AddItem("Base.Hammer") sb:getInventory():AddItem("Base.Axe")
  local seen
  local function pred(want) return function(item) seen[#seen + 1] = item:getType() return item:getType() == want end end
  seen = {} local r1 = c:getFirstEval(pred("Hammer")) E("eval.first", {found = ty(r1), seen = table.concat(seen, ",")})
  seen = {} local r2 = c:getFirstEvalRecurse(pred("Axe")) E("eval.first_recurse", {found = ty(r2), seen = table.concat(seen, ",")})
  seen = {} local r3 = c:getAllEvalRecurse(pred("Hammer")) E("eval.all_recurse", {n = r3:size(), seen = table.concat(seen, ",")})
  seen = {} local r4 = c:containsEval(pred("Apple")) E("eval.contains", {found = B(r4), seen = table.concat(seen, ",")})
  seen = {} local r5 = c:getSomeEvalRecurse(pred("Hammer"), 1) E("eval.some_recurse", {n = r5:size(), seen = table.concat(seen, ",")})
  seen = {} local n6 = c:getCountEval(pred("Hammer")) E("eval.count", {n = n6, seen = table.concat(seen, ",")})
  local ok7, e7 = pcall(function() return c:getFirstEval(function(item) error("raised") end) end)
  E("eval.error", {ok = B(ok7), err = tostring(e7):sub(1, 60)})
  local r8 = c:getFirstEvalArg(function(item, arg) return item:getType() == arg end, "Apple") E("eval.arg", {found = ty(r8)})
  local best = c:getBestEvalRecurse(function(item) return item:getCategory() == "Weapon" end, function(a, b) return a:getType() < b:getType() and -1 or 1 end)
  E("eval.best", {found = ty(best)})
  E("find.alt", {slash = ty(c:findItem("Axe/Apple", true, false)), slash_first_listed = ty(c:findItem("Apple/Axe", true, false)), typefood = ty(c:findItem("Type:Food", true, false)), typeweapon = ty(c:findItem("Type:Weapon", false, false)), has_slash = B(c:contains("Axe/Nope", true))})
end) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end
