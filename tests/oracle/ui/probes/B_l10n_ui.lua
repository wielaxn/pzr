-- context: menu
-- Interface-facing translation facts: language option, language object, fonts vs text, number formatting, content translations. Spec: translations L1 L2 L5 L8.
local core = getCore()
local tm = getTextManager()
local function try(f, ...)
	local ok, v = pcall(f, ...)
	if ok then return tostring(v) end
	return "ERR"
end
local lang = Translator.getLanguage()
P.emit("language", {option = core:getOptionLanguageName(), name = lang:name(), text = lang:text(), azerty = lang:isAzerty() and true or false,
	nonEnglishFonts = tm:isUsingNonEnglishFonts() and true or false, contentTr = core:getContentTranslationsEnabled() and true or false,
	smallHeight = tm:getFontHeight(UIFont.Small), dyslexic = core:getOptionEnableDyslexicFont() and true or false})
local avail = Translator.getAvailableLanguage()
local names = {}
for i = 0, avail:size() - 1 do names[#names + 1] = avail:get(i):name() .. "=" .. avail:get(i):text() end
P.emit("languages", {count = avail:size(), list = names})
local keys = {"UI_mainscreen_exit", "IGUI_GamePaused", "UI_Loading_Lua", "ContextMenu_Equip_Primary", "Tooltip_item_Weight", "IGUI_perks_Axe", "UI_Zz_missing_key"}
for _, k in ipairs(keys) do P.emit("text", {key = k, value = try(getText, k), width = tm:MeasureStringX(UIFont.Small, getText(k))}) end
-- argument formatting
for _, a in ipairs({5, 2.5, 1e10, 100000.5, 0.0001, 12345678.5, -0, "text"}) do
	P.emit("fmt", {arg = tostring(a), out = try(getText, "IGUI_skills_Multiplier", a), two = try(getText, "UI_servers_serverNb", a, 7), orNull = try(getTextOrNull, "IGUI_Sleep_NHours", a)})
end
P.emit("fmt_missing_arg", {out = try(getText, "UI_servers_serverNb"), one = try(getText, "UI_servers_serverNb", 3)})
-- literal backslash-n in a stored value is not converted by the engine
local v = getText("UI_Zz_missing_key\\n")
P.emit("backslash_n", {value = v, len = string.len(v)})
-- plural/gender: nothing in the engine; two keys with counts are chosen by Lua
