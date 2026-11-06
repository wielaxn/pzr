-- W1: instance weights against the script weights, over every item
local ctx = ...
local sm = getScriptManager()
local all = sm:getAllItems()
local diffs, total, kinds = 0, 0, {}
for i = 0, all:size() - 1 do
  local si = all:get(i)
  local full = si:getFullName()
  local ok, it = pcall(instanceItem, full)
  if ok and it then
    total = total + 1
    local row = { full = full, cls = (string.gsub(tostring(it:getClass()), "^class zombie%.inventory%.types%.", "")), script = si:getActualWeight(),
                  actual = it:getActualWeight(), weight = it:getWeight(), unequipped = it:getUnequippedWeight(), equipped = it:getEquippedWeight(), contents = it:getContentsWeight() }
    kinds[row.cls] = (kinds[row.cls] or 0) + 1
    if row.actual ~= row.script or row.weight ~= row.actual or row.contents ~= 0 or row.unequipped ~= row.actual then
      diffs = diffs + 1
      ctx.emit(row)
    end
  end
end
ctx.emit({tag = "summary", total = total, differing = diffs, kinds = kinds})
