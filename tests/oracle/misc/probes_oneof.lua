local emit = ...
emit("LOG " .. table.concat(ZZM_LOG or {}, ","))
local so = getSandboxOptions()
for _, n in ipairs({ "ZzmVersion", "ZzmCommon", "ZzmOnlyCommon", "Zombies" }) do
  local o = so:getOptionByName(n)
  emit("OPT " .. n .. " -> " .. tostring(o ~= nil))
end
emit("done")
