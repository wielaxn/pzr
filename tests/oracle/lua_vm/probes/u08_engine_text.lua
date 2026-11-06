-- strings that come from the engine: translation text in several languages
T("language now", function() return tostring(Translator.getLanguage()) end)
T("available languages", function()
    local l = Translator.getAvailableLanguage()
    local t = {}
    for i = 0, l:size() - 1 do t[#t + 1] = tostring(l:get(i)) end
    return table.concat(t, ",")
end)
local function nonascii(s)
    local t = {}
    for i = 1, #s do
        local b = string.byte(s, i)
        if b > 127 then t[#t + 1] = i .. ":" .. b end
    end
    return #t == 0 and "ascii-only" or table.concat(t, " ")
end
local keys = { "UI_Welcome", "UI_optionscreen_binding_Run", "IGUI_PlayerStats_Health", "UI_characreation_forename", "Sandbox_Zombies", "IGUI_Gender_Female", "UI_Cancel", "ContextMenu_Eat", "Tooltip_Weight", "IGUI_Name" }
local langs = Translator.getAvailableLanguage()
for i = 0, langs:size() - 1 do
    local lang = langs:get(i)
    local ok, e = pcall(Translator.setLanguage, lang)
    if not ok then out("setLanguage " .. tostring(lang) .. " ERR " .. tostring(e))
    else
        local res = {}
        for _, k in ipairs(keys) do
            local ok2, s = pcall(getText, k)
            if ok2 and type(s) == "string" then res[#res + 1] = k .. "=" .. #s .. "/" .. nonascii(s) else res[#res + 1] = k .. "=ERR" end
        end
        out("LANG " .. tostring(lang) .. " " .. table.concat(res, " | "))
    end
end
