-- Experiment M3: a mod file at media/profanity/locales/blacklist_en.txt (lower case name) replaces the stock list
-- (the file overlay is keyed by the lower-cased relative path).
local emit = ...
for _, t in ipairs({ "zzmbadword", "ZzmBadWord", "frobnicate", "fuck", "shit", "bitch", "ass", "hello" }) do
  emit(t .. "\t" .. tostring(profanityFilterCheck(t)) .. "\t" .. tostring(checkServerName(t)))
end
emit("done")
