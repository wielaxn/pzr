-- Script kind experiment probe: the scripts_dump lines (PzrScriptsDump.lua) of KIND whose name starts with one of
-- MARKS. Two header lines (before this text) set KIND (a kind name) and MARKS (a list of plain texts).
local emit = ...
PzrScriptsDump.marked(KIND, MARKS, emit)
emit("done")
