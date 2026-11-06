# Respawn over a whole 256 by 256 cell: four windows tile the cell (41, 36); every window is emptied before the trip and counted after it.
import time
WIN = [("A", 10580.5, 9276.5), ("B", 10644.5, 9276.5), ("C", 10644.5, 9404.5), ("D", 10580.5, 9404.5)]
EAST = (10894.5, 9404.5)
PROTECT = ("local p = getOnlinePlayers():get(0) local r = {} for _, f in ipairs({'setGodMod', 'setInvincible', 'setZombiesDontAttack'}) do "
           "local ok, e = pcall(function() p[f](p, true) end) r[#r + 1] = f .. '=' .. tostring(ok) end emit(table.concat(r, ' '))")

NEW = [0]

def alive(S):
    out = S.lua("local ps = getOnlinePlayers() if ps:size() == 0 then emit('none') else emit(tostring(ps:get(0):isDead())) end")
    if out and out[0] is False:
        return True
    S.log("bot_dead", out=out, age=S.age())
    try:
        S.bot.close()
    except Exception:
        pass
    S.bot = None
    NEW[0] += 1
    S.bot = S.run.add_bot(f"botN{NEW[0]}x{int(time.time()) % 10000}")
    time.sleep(3)
    S.lua(PROTECT)
    return False

def tile(S, tag, order):
    for name in order:
        _, x, y = [w for w in WIN if w[0] == name][0]
        S.go(x, y, settle=3)
        S.census(f"{tag}_{name}")

def clear_all(S, tag):
    for name in "CBAD":
        _, x, y = [w for w in WIN if w[0] == name][0]
        S.go(x, y, settle=2)
        S.clear("true")
    S.log("cleared_cell", tag=tag, age=S.age())

def job(S):
    S.lua(PROTECT)
    alive(S)
    tile(S, "t0", "CBAD")
    for H in (5, 13, 7, 19, 11, 25, 17, 31, 37, 49):
        S.log("trial", H=H)
        alive(S)
        clear_all(S, f"H{H}")
        S.go(*EAST)
        S.stay(H)
        ok = alive(S)
        if not ok:
            S.log("bot_respawned_at_home", H=H)
        tile(S, f"H{H}", "CBAD")
