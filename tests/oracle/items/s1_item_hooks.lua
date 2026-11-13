-- S1 probe 6: what the creation hooks of a few items draw: the names and mod data values of 400 new items each, as value counts.
-- Server script; receives ctx; one JSON line per item. Run with tools/oracle/sim.py --script ... --id s1_hooks --bot --fast-stop.
local ctx = ...
local function g(o, m, ...) local ok, v = pcall(function(...) return o[m](o, ...) end, ...) if ok then return v == nil and "nil" or v end return "err" end

local function counts_of(t)
  local names = {}
  for k in pairs(t) do names[#names + 1] = k end
  table.sort(names)
  local parts = {}
  for _, k in ipairs(names) do parts[#parts + 1] = k .. " = " .. t[k] end
  return table.concat(parts, " | ")
end

local function sample(full, n)
  local names, fields = {}, {}
  for i = 1, n do
    local it = instanceItem(full)
    if it then
      local name = tostring(g(it, "getName"))
      names[name] = (names[name] or 0) + 1
      for key, value in pairs(it:getModData()) do
        fields[key] = fields[key] or {}
        local text = tostring(value)
        fields[key][text] = (fields[key][text] or 0) + 1
      end
      local pages = tostring(g(it, "getNumberOfPages"))
      fields["#pages"] = fields["#pages"] or {}
      fields["#pages"][pages] = (fields["#pages"][pages] or 0) + 1
    end
  end
  local out = {item = full, tag = "hooks.sample", names = counts_of(names)}
  for key, values in pairs(fields) do out["f:" .. key] = counts_of(values) end
  ctx.emit(out)
end

for _, full in ipairs({"Base.Newspaper", "Base.Newspaper_Dispatch_New", "Base.Magazine", "Base.Hat_GasMask", "Base.IDcard", "Base.IDcard_Male", "Base.IDcard_Female",
  "Base.FishingRod", "Base.BookCarpentry1", "Base.TestMug", "Base.Brochure"}) do
  local ok, err = pcall(sample, full, 400)
  if not ok then ctx.emit({tag = "section_error", item = full, err = tostring(err):sub(1, 120)}) end
end
