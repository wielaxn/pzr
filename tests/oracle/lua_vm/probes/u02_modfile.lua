-- strings from a mod Lua file (loaded by the game itself, not by loadstring)
if not ZzrUni then out("ZzrUni missing") else
    for _, k in ipairs({ "eacute", "euro", "emoji", "mixed", "latin1", "single", "long", "escaped" }) do
        out(k .. " => " .. codes(ZzrUni[k]))
    end
    local ks = {}
    for k, v in pairs(ZzrUni) do if type(v) == "number" then ks[#ks + 1] = codes(k) end end
    out("number-valued key => " .. table.concat(ks, " ; "))
    out("comment_ok => " .. tostring(ZzrUni.comment_ok))
end
