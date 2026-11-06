# Does the time an area is watched before it is left decide redistribution? Each place is watched for W game hours, then the bot is away for 40 hours, then each place is visited again.
PLACES = [("E", 10940.5, 9400.5, 13), ("P1", 10640.5, 9600.5, 26), ("P2", 10900.5, 9600.5, 26), ("P4", 10900.5, 9850.5, 6), ("P3", 10640.5, 9850.5, 13),
          ("P5", 10640.5, 10100.5, 6), ("P6", 10900.5, 10100.5, 0.2), ("P8", 10900.5, 10350.5, 13), ("P7", 10640.5, 10350.5, 0.2), ("H", 10640.5, 9400.5, 13)]
AWAY = (11300.5, 9400.5)

def job(S):
    for name, x, y, w in PLACES:
        S.go(x, y, settle=3)
        S.census(f"{name}_arrive")
        S.stay(w)
        S.census(f"{name}_leave")
    S.go(*AWAY)
    S.stay(40)
    for name, x, y, w in PLACES:
        S.go(x, y, settle=3)
        S.census(f"{name}_return")
