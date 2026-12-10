#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_k14_klein (CaiGpsNav + Vega Volatile). Zeilenformat: siehe drv_k14_klein.cpp.
import random, sys
R = random.Random(20261207)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
out = ["cairegs 0 0 0 -", "vegadef 0 0 0 -"]
def g(x):
    return repr(float(x)) if x == x and abs(x) != float("inf") else ("nan" if x != x else ("inf" if x > 0 else "-inf"))
def port():
    r = R.random()
    if r < 0.5: return "0"
    if r < 0.7: return "%d" % R.choice([1, 2, 3, 5])
    if r < 0.85: return "%d:%d" % (R.choice([0, 1, 3]), R.choice([50, 100, 101, 400, 1500]))
    return "%d:%d:%d" % (R.choice([0, 1, 2]), R.choice([0, 60, 120]), R.randrange(1, 6))
def cancel(): return R.choice(["0"] * 6 + [str(R.randrange(1, 8))])
def val():
    k = R.random()
    if k < 0.4: return R.uniform(-5, 80)
    if k < 0.6: return R.randrange(-3000, 9000) / 10.0
    if k < 0.75: return R.choice([0.0, -0.0, 0.04, 0.05, 0.06, 0.049999, 0.5, 1.5, 2.5, -0.5, -1.5, -2.5, 429496729.4, 429496729.5, 429496730.0, 4e9, 1e20, -1e20, 1e300, float("inf"), float("-inf"), float("nan"), 2147483647.4, 2147483647.5, 2147483648.0, -2147483648.0, -2147483648.5, -2147483649.0])
    return R.uniform(-1e6, 1e6)
for _ in range(N):
    k = R.random()
    if k < 0.3:
        out.append("caien %s %s %s -" % (port(), cancel(), R.choice(["0", "9600"])))
    elif k < 0.6:
        out.append("vegacopy 0 0 0 - %s %s %d" % (g(val()), g(val()), R.randrange(2)))
    else:
        u = lambda: R.choice([0, 1, 10133, 99999, 4294967295, 4294967294, R.randrange(0, 2**32), R.randrange(0, 20000)])
        i = lambda: R.choice([0, -1, 1, 2147483647, -2147483648, R.randrange(-2**31, 2**31), R.randrange(-500, 5000)])
        out.append("vegasend %s %s 0 - %d %d %d %d %d" % (port(), cancel(), u(), u(), i(), u(), R.randrange(2)))
print("\n".join(out))
