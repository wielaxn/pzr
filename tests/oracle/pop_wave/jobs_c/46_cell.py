# Four windows that tile a whole 256 by 256 cell: a census at each; the union is the cell's zombies.
CELLS = {"c41_38": ([10580.5, 10644.5], [9788.5, 9916.5], (10624, 9856)), "c42_38": ([10836.5, 10900.5], [9788.5, 9916.5], (10880, 9856))}

def job(S):
    for name, (xs, ys, mid) in CELLS.items():
        S.intensity(f"{name}_int", mid[0], mid[1], 22)
        k = 0
        for y in ys:
            for x in (xs if ys.index(y) == 0 else list(reversed(xs))):
                S.go(x, y, settle=4)
                S.census(f"{name}_w{k}")
                k += 1
        # and again in the same order, to see the share of zombies that sit still over the reload
        for y in ys:
            for x in (xs if ys.index(y) == 0 else list(reversed(xs))):
                S.go(x, y, settle=4)
                S.census(f"{name}_v{k}")
                k += 1
