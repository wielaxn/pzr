-- context: menu
-- The translator credits the credits screen reads: the shape of what the two calls give (table, keys, values) and how the Lua may walk them.
local function try(fn)
	local ok, value = pcall(fn)
	return tostring(ok) .. ":" .. tostring(value)
end
local table_ = CreditsRole.getTranslatorCredits()
local first_key, first_value
for key, value in pairs(table_) do
	if string.sub(key, 1, 4) == "Fran" then first_key, first_value = key, value end
end
local language = Translator.getLanguage()
local list = CreditsRole.getTranslatorCreditsList(language)
local count = 0
for _ in pairs(table_) do count = count + 1 end
P.emit("shape", {
	table_type = type(table_),
	entries = count,
	key_type = type(first_key),
	value_type = type(first_value),
	value_size = try(function() return first_value:size() end),
	value_length_operator = try(function() return #first_value end),
	value_index_one = try(function() return first_value[1] end),
	value_get_zero = try(function() return first_value:get(0) end),
	list_type = type(list),
	list_size = try(function() return list:size() end),
	list_first = try(function() return "[" .. tostring(list:get(0)) .. "]" end),
	list_length_operator = try(function() return #list end),
	english_text = try(function() return language:text() end),
	list_for_text_argument = try(function() return CreditsRole.getTranslatorCreditsList(language:text()):size() end),
	list_for_name_argument = try(function() return CreditsRole.getTranslatorCreditsList(language:name()):size() end),
})
local roles = {}
for _, group in ipairs({ CreditsRoleGroup.getAll():get(5), CreditsRoleGroup.getAll():get(14) }) do
	roles[#roles + 1] = tostring(group:getTitle()) .. " roles=" .. group:getRoles():size() .. " first_role_names=" .. group:getRoles():get(0):getNames():size() .. " logo=" .. tostring(group:getLogo())
end
P.emit("groups", { rows = roles })
