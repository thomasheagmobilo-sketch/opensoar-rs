import random, struct, sys, math
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
random.seed(20261203)
h = lambda x: struct.pack('>d', x).hex()
NAN = "7ff8000000000000"
LIM = 1 << 61   # |t| < 2^61: Differenz passt in int64 (kein Vorzeichenueberlauf im Original)
STEPS = [0, 1, 999, 1000, 1001, 500, 1_000_000, 500_000_000, 1_999_999_999, 2_000_000_000, 2_000_000_001,
         3_000_000_000, 10**12, 10**15, 10**18, -1, -1000, -5_000_000_000, -10**15]
def zv(): return random.choice([h(random.uniform(-100, 100)), h(0.0), h(-0.0), h(1e300), h(-1e300), NAN, h(float('inf'))]) if random.random() < 0.25 else h(random.uniform(-100, 100))
def vv(): return random.choice([h(random.uniform(0.1, 10)), h(0.0), h(1e-300), h(1e300), NAN, h(float('inf')), h(-1.0)]) if random.random() < 0.25 else h(random.uniform(0.1, 10))
for _ in range(N):
    mode = random.randrange(4)
    va = random.choice([h(0.0), h(1.0), h(0.25), h(1e-9), h(1e9), NAN])
    n = random.randint(1, 12)
    t = random.choice([0, 1000, 5_000_000_000, 1 << 60, -(1 << 60), 123456789012345, 0])
    ops = []
    for __ in range(n):
        r = random.random()
        if r < 0.82:
            t += random.choice(STEPS)
            t = max(-LIM + 1, min(LIM - 1, t))
            ops.append(f"u {zv()} {vv()} {t}")
        elif r < 0.92:
            ops.append(f"r {zv()} {random.choice([h(0.0), h(1.5), NAN])}")
        else:
            ops.append(f"a {random.choice([h(0.0), h(2.0), NAN, h(1e9)])}")
    print(f"kal1 {mode} {va} {n} " + " ".join(ops))

# w16: KalmanFilter1d direkt mit beliebigem dt (auch <= 0, NaN, 0, -0, inf, riesig): Original-assert ist im Release wirkungslos
DTS = [0.0, -0.0, -1.0, -1e-9, 1e-9, 1.0, 0.5, 1e300, -1e300, float('inf'), float('-inf')]
for _ in range(max(250, N // 4)):
    va = random.choice([h(0.0), h(1.0), h(0.25), h(1e-9), h(1e9), NAN])
    n = random.randint(1, 10)
    ops = []
    for __ in range(n):
        r = random.random()
        if r < 0.85:
            dt = random.choice([h(d) for d in DTS] + [NAN, h(random.uniform(-3, 3)), h(random.uniform(0.001, 5))])
            ops.append(f"u {zv()} {vv()} {dt}")
        elif r < 0.93:
            ops.append(f"r {zv()} {random.choice([h(0.0), h(1.5), NAN])}")
        else:
            ops.append(f"a {random.choice([h(0.0), h(2.0), NAN, h(1e9)])}")
    print(f"kal2 {va} {n} " + " ".join(ops))
