#!/usr/bin/env python3
"""Executable model of the game's string.format %f and %g, fitted to oracle output (probe m01_math, 1,633 rows x 4 formats).
Written from the measured rule (see spec/lua-vm/number-format.md), uses Python floats (IEEE doubles). Also the checker:

    python3 tests/oracle/lua_vm/numfmt_model.py .local/lua_vm/m01_math.txt
"""
import math, re, sys


def floor(x):
    return float(math.floor(x))


def game_round(x):
    """Round to an integral value; ties go to the even neighbour. Negative values are mirrored."""
    if x < 0.0:
        return -game_round(-x)
    x += 0.5
    f = floor(x)
    return f - (int(f) & 1) if f == x else f


def pow10(n):
    """10^n as the double of a signed 64-bit integer power (wraps around for n >= 19, as the original's integer power does)."""
    if n <= 0:
        return 1.0
    v = (10 ** n) & 0xFFFFFFFFFFFFFFFF
    return float(v - (1 << 64) if v >= 1 << 63 else v)


def round_to_decimals(x, p):
    scale = pow10(p)
    return game_round(x * scale) / scale


def round_to_significant(x, p):
    if x == 0.0:
        return 0.0
    if x < 0.0:
        return -round_to_significant(-x, p)
    low = pow10(p - 1)
    high = low * 10.0
    mult = 1.0
    while mult * x < low:
        mult *= 10.0
    while mult * x >= high:
        mult /= 10.0
    return game_round(x * mult) / mult


def digits_of(value, min_digits=0, print_zero=False):
    """Decimal digits of a non-negative integral double, produced by repeated division (so huge values pick up rounding noise)."""
    out = []
    while value > 0.0 or min_digits > 0:
        nxt = floor(value / 10)
        out.append("0123456789"[int(value - nxt * 10)])
        value = nxt
        min_digits -= 1
    if not out and print_zero:
        return "0"
    return "".join(reversed(out))


def fixed_digits(v, p, keep_point=False):
    number = round_to_decimals(v, p)
    i_part = floor(number)
    f_part = number - i_part
    for _ in range(p):
        f_part *= 10.0
    f_part = game_round(i_part + f_part) - i_part
    s = digits_of(i_part, 0, True)
    if keep_point or p > 0:
        s += "."
    return s + digits_of(f_part, p)


def significant_digits(number, sd, keep_zeros):
    i_part = floor(number)
    out = digits_of(i_part, 0, True)
    f_part = round_to_significant(number - i_part, sd)
    not_started = i_part == 0.0 and f_part != 0.0
    zeros_before, scan, i = 0, sd, 0
    while i < scan:
        f_part *= 10.0
        if floor(f_part) == 0.0 and f_part != 0.0:
            zeros_before += 1
            if not_started:
                scan += 1
        i += 1
    f_part = game_round(f_part)
    if not keep_zeros:
        while f_part > 0.0 and f_part % 10.0 == 0.0:
            f_part /= 10.0
            sd -= 1
    tail = "0" * zeros_before + digits_of(f_part)
    n = len(digits_of(f_part))
    if keep_zeros and n < sd:
        tail += "0" * (sd - n - zeros_before)
    if not keep_zeros and tail == "":
        return out
    return out + "." + tail


def scientific(x, precision, significant):
    exponent = 0
    for _ in range(2):
        if x >= 1.0:
            while x >= 10.0:
                x /= 10.0
                exponent += 1
        else:
            while 0.0 < x < 1.0:
                x *= 10.0
                exponent -= 1
        x = round_to_decimals(x, precision)
    mant = significant_digits(x, precision, False) if significant else fixed_digits(x, precision)
    return mant + "e" + ("+" if exponent >= 0 else "-") + digits_of(float(abs(exponent)), 2)


def fmt_f(v, p=6):
    if math.isnan(v) or math.isinf(v):
        return ("-" if v < 0 else "") + ("inf" if math.isinf(v) else "nan")
    neg = v < 0 or (v == 0 and math.copysign(1, v) < 0)
    return ("-" if neg else "") + fixed_digits(-v if neg else v, p)


def fmt_g(v, p=6):
    if math.isnan(v) or math.isinf(v):
        return ("-" if v < 0 else "") + ("inf" if math.isinf(v) else "nan")
    p = max(p, 1)
    neg = v < 0 or (v == 0 and math.copysign(1, v) < 0)
    if neg:
        v = -v
    x = round_to_significant(v, p)
    if x == 0.0 or 1e-4 <= x < pow10(p):
        if x == 0.0:
            size = 1
        elif floor(x) == 0.0:
            size = 0
        else:
            size, t = 1, x
            while t >= 10.0:
                t /= 10.0
                size += 1
        body = significant_digits(x, p - size, False)
    else:
        body = scientific(x, p - 1, True)
    return ("-" if neg else "") + body


def check(path):
    sys.path.insert(0, str(__import__("pathlib").Path(path).resolve().parents[0]))
    rows = []
    for line in open(path):
        m = re.match(r"M (\w+) ([^|]*?) ?\| (.*)$", line.rstrip("\n"))
        if not m:
            continue
        parts = [x.strip() for x in m.group(3).split(" | ")]
        if len(parts) < 6 or parts[1] == "SKIPPED" or parts[0] in ("MISSING", "ERR"):
            continue
        try:
            r = float(parts[0])
        except ValueError:
            continue
        rows.append((r, parts))
    stats = {"g17": [0, 0], "g15": [0, 0], "g16": [0, 0], "f17": [0, 0]}
    bad = []
    for r, p in rows:
        for key, idx, fn, prec in (("g17", 1, fmt_g, 17), ("g15", 2, fmt_g, 15), ("g16", 3, fmt_g, 16), ("f17", 4, fmt_f, 17)):
            try:
                got = fn(r, prec)
            except Exception as e:  # noqa
                got = "EXC " + str(e)
            stats[key][1] += 1
            if got == p[idx]:
                stats[key][0] += 1
            elif len(bad) < 25:
                bad.append((key, r, p[idx], got))
    for k, (a, b) in stats.items():
        print(k, a, "of", b)
    for b in bad:
        print("DIFF", b)


if __name__ == "__main__":
    check(sys.argv[1])
