local emit = ...
emit("LOG " .. table.concat(ZZM_LOG or {}, ","))
emit("getDir=" .. tostring(getDir()))
emit("done")
