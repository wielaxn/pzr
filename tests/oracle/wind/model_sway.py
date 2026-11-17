#!/usr/bin/env python3
"""Reference model of the wind sway of one object (spec/render/wind-objects.md WO3 to WO6), written from the spec's rules.

    python3 tests/oracle/wind/model_sway.py            # prints the expected statistics per class, wind type and wind
The model is one shared effect: a sequence of segments, each a cosine ease from the last target to a new random target over a random number of updates.
`Effect.step(wind, angle)` advances one update (the game speed multiplier is 1). The shift of the top corners is (x1, y1) for the left and (x2, y2) for the right one.
"""
import math
import random
import statistics

# class -> wind type -> (calm threshold, skew, vertical skew); the vertical skew is only used by the tree-like class
TREE_LIKE = {1: (0.08, 0.6, 0.04), 2: (0.15, 0.3, 0.06), 3: (0.30, 0.15, 0.04)}
PLAIN = {1: (0.02, 0.575, None), 2: (0.20, 0.375, None), 3: (0.60, 0.175, None)}


def ease(t):
    return (1.0 - math.cos(t * math.pi)) / 2.0


class Effect:
    def __init__(self, tree_like, wind_type, rng):
        self.tree_like, self.wind_type, self.rng = tree_like, wind_type, rng
        self.cur, self.max, self.gust = 0.0, 0.0, False
        self.last = [0.0, 0.0, 0.0, 0.0]      # x1 y1 x2 y2
        self.target = [0.0, 0.0, 0.0, 0.0]
        self.value = [0.0, 0.0, 0.0, 0.0]
        self.segments = []                    # lengths of the finished segments

    def new_target(self, wind, angle):
        u = self.rng.uniform
        table = TREE_LIKE if self.tree_like else PLAIN
        threshold, skew, skew_y = table[self.wind_type]
        w = 0.0 if wind <= threshold else (wind - threshold) / (1.0 - threshold)
        inv = min(1.0, max(0.0, 1.0 - w))
        if self.tree_like:
            self.max = u(20 + 100 * inv, 70 + 200 * inv)
            calm = 0.01
        else:
            self.max = u(20 + 50 * inv, 60 + 100 * inv)
            calm = 0.05
        self.cur = 0.0
        if w <= calm:
            self.target = [0.0, 0.0, 0.0, 0.0]
            return
        shake = (0.6 * w + 0.4 * w * w) if self.tree_like else (0.55 * w + 0.45 * w * w)
        reach, end = (0.6, 0.75) if self.tree_like else (0.9, 0.95)
        if self.gust:
            x = u(-0.1 + reach * w, 1.0) * angle
            if u(0, 1) > u(0, end * w):
                self.gust = False
        else:
            x = u(-0.1, 0.2) * angle
            self.gust = True
        if self.tree_like:
            x *= skew * shake
            amp = 0.01 + skew_y * shake
            y1, y2 = u(-1, 1) * amp, u(-1, 1) * amp
        else:
            x *= 0.025 + skew * shake
            amp = 0.05 * shake
            y1, y2 = (u(-1, 1) * amp, u(-1, 1) * amp) if w > 0.5 else (0.0, 0.0)
        self.target = [x, y1, x, y2]

    def step(self, wind, angle):
        self.cur += 1.0
        if self.cur >= self.max:
            if self.max > 0:
                self.segments.append(self.max)
            self.last = list(self.target)
            self.new_target(wind, angle)
        else:
            t = self.cur / self.max
            self.value = [a * (1 - ease(t)) + b * ease(t) for a, b in zip(self.last, self.target)]


def statistics_for(tree_like, wind_type, wind, updates=60000, seed=1, angle=1.0):
    rng = random.Random(seed)
    e = Effect(tree_like, wind_type, rng)
    xs, ys = [], []
    for _ in range(updates):
        e.step(wind, angle)
        xs.append(e.value[0])
        ys.append(e.value[1])
    ax = sorted(abs(v) for v in xs)
    return {"mean_abs_x": statistics.fmean(ax), "p95_abs_x": ax[int(0.95 * len(ax))], "max_abs_x": ax[-1], "mean_x": statistics.fmean(xs),
            "mean_abs_y": statistics.fmean(abs(v) for v in ys), "segment": statistics.fmean(e.segments) if e.segments else float("nan")}


def main():
    print("class wind_type wind | mean|x| p95|x| max|x| mean x | mean|y| | mean segment (updates)")
    for tree_like in (True, False):
        for wt in (1, 2, 3):
            for wind in (0.0, 0.1, 0.2, 0.3, 0.5, 0.7, 1.0):
                s = statistics_for(tree_like, wt, wind)
                print(f"{'tree ' if tree_like else 'plain'} {wt} {wind:4.2f} | {s['mean_abs_x']:.4f} {s['p95_abs_x']:.4f} {s['max_abs_x']:.4f} {s['mean_x']:+.4f} | {s['mean_abs_y']:.4f} | {s['segment']:.1f}")


if __name__ == "__main__":
    main()
