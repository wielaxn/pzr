-- Reset module: a fresh player object per case on a loaded square (the bot's neighbourhood). The case refers to it as the
-- name "player". setup.place picks the square: "indoors" (default; a free square inside a room) or "outdoors" (a free
-- square outside any room), both found by scanning around the bot once. Each player starts with no inventory, nothing worn or
-- held, no traits, default stats, no profession (empty experience boost map) and no experience.
local SCAN_RADIUS = 30
local spots = nil

local function find_spots(env)
    local cell = getCell()
    local cx, cy = math.floor(env.origin.x), math.floor(env.origin.y)
    local found = {}
    for r = 1, SCAN_RADIUS do
        for dx = -r, r do
            for dy = -r, r do
                if math.max(math.abs(dx), math.abs(dy)) == r then
                    local sq = cell:getGridSquare(cx + dx, cy + dy, 0)
                    if sq and sq:isFree(false) then
                        if sq:isInARoom() and not found.indoors then found.indoors = sq end
                        if sq:isOutside() and not sq:isInARoom() and not found.outdoors then found.outdoors = sq end
                    end
                end
            end
        end
        if found.indoors and found.outdoors then break end
    end
    if not (found.indoors and found.outdoors) then error("no indoor and outdoor square near the bot") end
    return found
end

-- A case that never names the player, its inventory, statistics, experience or the square, and uses only plain calls and control steps, gets no player object
-- (a player object is heavy: thousands of cases without this check ran the server out of memory).
local PLAIN_OPS = { call = true, ["repeat"] = true, set_clock = true, set_multiplier = true, set_table = true, scale_table = true, read_table = true }
local function needs_player(case)
    for _, s in ipairs(case.steps or {}) do
        if not PLAIN_OPS[s.op] then return true end
    end
    for _, name in ipairs({ "player", "inventory", "stats", "xp", "square" }) do
        if case_refers_to(case, name) then return true end
    end
    return false
end

table.insert(RESET, function(env, case)
    if not needs_player(case) then
        env.named.player, env.named.square, env.named.inventory, env.named.stats, env.named.xp = nil, nil, nil, nil, nil
        return
    end
    spots = spots or find_spots(env)
    local sq = spots[(case.setup and case.setup.place) or "indoors"]
    local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), sq:getX() + 0.5, sq:getY() + 0.5, 0)
    env.named.player = p
    env.named.square = sq
    env.named.inventory = p:getInventory()
    env.named.stats = p:getStats()
    env.named.xp = p:getXp()
end)
