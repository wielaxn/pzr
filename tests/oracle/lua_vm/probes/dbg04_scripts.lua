-- debug mode probe 4 (written for this project): a script entry marked DebugOnly; needs --extra-mod .local/lua_vm/zzr_dbgscript
T("getDebug", function() return getDebug() end)
T("plain item", function() return getScriptManager():FindItem("zzr.ZzrPlainItem") ~= nil end)
T("debug only item", function() return getScriptManager():FindItem("zzr.ZzrDebugOnlyItem") ~= nil end)
T("disabled item", function() return getScriptManager():FindItem("zzr.ZzrDisabledItem") ~= nil end)
T("instance debug only", function() local i = instanceItem("zzr.ZzrDebugOnlyItem"); return i ~= nil end)
T("pen exists", function() return getScriptManager():FindItem("Base.Pen") ~= nil end)
