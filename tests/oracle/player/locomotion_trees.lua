-- Trees, hedges and bushes (spec/sim/player-locomotion.md PL-T rules): which squares put the player into the "in trees" walk, how the walk and run variables
-- change with the size of the tree, and the speed through each kind. Lists the objects of the east arm of the open field (lib.lua CENTRE) and of the trees
-- of the loaded map near it, then walks through chosen squares.
-- Run: python3 tools/oracle/client_motion.py --accept-tos --label player-trees --script tests/oracle/player/locomotion_trees.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local SETTLE = 60
local EAST = { "s", "d" }
local cell = getCell()

local function joined(...)
	local out = {}
	for _, list in ipairs({ ... }) do for _, k in ipairs(list) do out[#out + 1] = k end end
	return out
end

local function describeSquare(sq)
	local objs = {}
	local list = sq:getObjects()
	for i = 0, list:size() - 1 do
		local o = list:get(i)
		local sprite = Pz.call(o, "getSprite")
		local props = sprite and Pz.call(sprite, "getProperties")
		local mv = props and Pz.call(props, "Val", "Movement")
		local tr = props and Pz.call(props, "Val", "tree")
		objs[#objs + 1] = tostring(sprite and Pz.call(sprite, "getName")) .. "|" .. tostring(Pz.call(o, "getObjectName")) .. "|move=" .. tostring(mv)
			.. "|treeprop=" .. tostring(tr) .. "|size=" .. tostring(Pz.call(o, "getSize")) .. "|bush=" .. tostring(Pz.call(o, "isBush"))
	end
	return table.concat(objs, ";")
end

local function standOn(x, y)
	Pz.tpHold(x, y, 0, 60, 6)
	Pz.wait(SETTLE)
	M.quiet(false)
	Pz.tpHold(x, y, 0, 20, 6)
	Pz.wait(8)
end

local function readFlags(tag, x, y)
	Pz.log({ ev = "trees_flags", tag = tag, x = x, y = y, inTrees = Pz.call(p, "isInTrees"), inTreesNoBush = Pz.call(p, "isInTreesNoBush"),
		intrees_var = Pz.call(p, "getVariableBoolean", "intrees"), walk = Pz.call(p, "getVariableFloat", "WalkSpeed", -99), run = Pz.call(p, "getVariableFloat", "RunSpeed", -99),
		walkTrees = Pz.call(p, "getVariableFloat", "WalkSpeedTrees", -99), anim = Pz.call(p, "getAnimationStateName") })
end

-- 1. the east arm: every square 4 to 12 tiles east of the centre
for dx = 4, 12 do
	local x, y = math.floor(C.x) + dx, math.floor(C.y)
	local sq = cell:getGridSquare(x, y, 0)
	if sq then
		Pz.log({ ev = "arm_square", x = x, y = y, objs = describeSquare(sq), tree = Pz.call(sq, "HasTree"), bush = Pz.call(sq, "hasBush"), free = Pz.call(sq, "isFree", false) })
		standOn(x + 0.5, y + 0.5)
		readFlags("arm_" .. dx, x, y)
	end
end

-- 2. trees of the loaded map near the field: one square for each size found
local bySize = {}
for x = math.floor(C.x) - 45, math.floor(C.x) + 45 do
	for y = math.floor(C.y) - 45, math.floor(C.y) + 45 do
		local sq = cell:getGridSquare(x, y, 0)
		if sq and Pz.call(sq, "HasTree") then
			local tree = Pz.call(sq, "getTree")
			local size = tree and Pz.call(tree, "getSize")
			if size and not bySize[size] then bySize[size] = { x, y } end
		end
	end
end
for size = 1, 8 do
	local at = bySize[size]
	if at then
		local sq = cell:getGridSquare(at[1], at[2], 0)
		Pz.log({ ev = "tree_found", size = size, x = at[1], y = at[2], objs = describeSquare(sq), blocked_w = Pz.call(sq, "isBlockedTo", cell:getGridSquare(at[1] - 1, at[2], 0)) })
		standOn(at[1] + 0.5, at[2] + 0.5)
		readFlags("tree_size" .. size, at[1], at[2])
		-- walk east through the square from 3 tiles west, if the squares in between are free
		local ok = true
		for k = -3, 3 do
			local s2 = cell:getGridSquare(at[1] + k, at[2], 0)
			if not s2 or (k ~= 0 and not s2:isFree(false)) then ok = false end
		end
		if ok then
			standOn(at[1] - 2.5, at[2] + 0.5)
			M.run("tree_walk_size" .. size, EAST, 6, 900, p:getX(), p:getY())
			standOn(at[1] - 2.5, at[2] + 0.5)
			M.run("tree_run_size" .. size, joined({ "shift" }, EAST), 6, 900, p:getX(), p:getY())
		else
			Pz.log({ ev = "tree_row_not_free", size = size })
		end
	else
		Pz.log({ ev = "tree_size_absent", size = size })
	end
end
if not Pz.suite then Pz.done() end
