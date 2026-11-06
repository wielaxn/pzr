-- Lua-Java bridge probe 19: break callbacks whose name resolves to something unusual, one fresh item type per case
-- (the first successful lookup of a name is kept, see b18). Written for this project.
local rawemit = emit
local function emit(line)
    for _ = 1, 8 do if pcall(rawemit, line) then return end end
end
local function breakNew(type_)
    local it = instanceItem(type_)
    local ok, a = pcall(function() it:setCondition(0) return "returned" end)
    return tostring(ok) .. " " .. tostring(a) .. " cond=" .. tostring(it:getCondition()) .. " broken=" .. tostring(it:isBroken())
end
local names = {}
for _, t in ipairs({ "Base.Machete", "Base.HuntingKnife", "Base.KitchenKnife", "Base.MeatCleaver", "Base.Axe", "Base.Hammer" }) do
    local ok, v = pcall(function() return instanceItem(t):getOnBreak() end)
    emit(t .. " onBreak=" .. tostring(v))
end
local saved = OnBreak
-- 1. a function that raises an error
OnBreak.Machete = function(item, player) error("callback boom") end
emit("1 erroring function: " .. breakNew("Base.Machete"))
emit("1b after error, same item type again: " .. breakNew("Base.Machete"))
-- 2. a function that returns values
OnBreak.HuntingKnife = function(item, player) return 1, 2, 3 end
emit("2 returning function: " .. breakNew("Base.HuntingKnife"))
-- 3. a name that resolves to a string
OnBreak.KitchenKnife = "text"
emit("3 string value: " .. breakNew("Base.KitchenKnife"))
-- 4. a name that resolves to a table
OnBreak.MeatCleaver = {}
emit("4 table value: " .. breakNew("Base.MeatCleaver"))
-- 5. the whole table is nil
OnBreak = nil
emit("5 OnBreak table nil: " .. breakNew("Base.Axe"))
OnBreak = 5
emit("5b OnBreak is a number: " .. breakNew("Base.Hammer"))
OnBreak = saved
-- 6. a global function with a plain name looked up by a data field is not possible here (no item names one);
--    a callback that breaks another item inside itself (re-entry)
local depth = 0
OnBreak.HandAxe = function(item, player)
    depth = depth + 1
    if depth < 3 then instanceItem("Base.HandAxe"):setCondition(0) end
end
emit("6 re-entrant: " .. breakNew("Base.HandAxe") .. " depth=" .. depth)
emit("done")
