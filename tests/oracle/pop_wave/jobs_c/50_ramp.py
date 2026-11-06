import time
PLACES = [("P1", 10640.5, 9600.5), ("P2", 10900.5, 9600.5), ("P4", 10900.5, 9850.5), ("P3", 10640.5, 9850.5),
          ("P5", 10640.5, 10100.5), ("P6", 10900.5, 10100.5), ("P8", 10900.5, 10350.5), ("P7", 10640.5, 10350.5)]

def visit(S, tagp, places):
    for name, x, y in places:
        S.go(x, y, settle=3)
        S.census(f"{tagp}_{name}")

def job(S):
    # stock options: peak multiplier 1.5 at day 28
    S.log("age", age=S.age(), nights=S.lua("emit(tostring(getGameTime():getNightsSurvived()))"))
    S.lua("getGameTime():setNightsSurvived(14) emit('jump')")
    S.log("age_after_jump", age=S.age())
    visit(S, "d14", PLACES[:4])
    a0 = S.age()
    S.mpd(0.5)
    while S.age() < 28 * 24:
        time.sleep(4)
    S.mpd(90)
    S.log("age_day28", age=S.age())
    visit(S, "d28", PLACES)
    visit(S, "d28new", [("Q1", 10640.5, 10620.5), ("Q2", 10900.5, 10620.5)])
