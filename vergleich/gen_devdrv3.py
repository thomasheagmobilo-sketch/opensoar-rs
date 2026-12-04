#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_devdrv3 (w8d: Generic, NmeaOut, XCOM760, ATR833, ...). Zeilenformat: siehe drv_devdrv3.cpp.
# Argument N = Fälle JE Hauptfunktion (Nebenfunktionen N/4, mindestens 100).
import random, sys
R = random.Random(20261202)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
SEC_N = max(100, N // 4)
out = []

def H(b):
    return b.hex() if b else "-"

def emit(op, args, ws=None, cancel=None, clk=None):
    if ws is None: ws = R.choice(["0", "0", "0", "1", "3", "5"])
    if cancel is None: cancel = R.choice([0, 0, 0, 0, 1, 2, 3])
    if clk is None: clk = R.choice(["0", "1.5", "12", "12", "1000.7", "60000000"])
    out.append(" ".join([op, str(ws), str(cancel), str(clk)] + [str(a) for a in args]))

def valid_khz():
    while True:
        k = R.randrange(118000, 137000, 5)
        if k % 25 != 20: return k

def any_khz():
    r = R.random()
    if r < 0.5: return valid_khz()
    if r < 0.6: return R.choice([118010, 119010, 120010, 118000, 136975, 136995])  # 0x02-Bytes im Kanalbyte
    return R.choice([0, 5, 117995, 118020, 137000, 100000, 118003, 125020, 130000, 136980, R.randrange(0, 200000)])

for r in "gnxa": emit("reg", [r], "0", 0, "0")
for _ in range(max(100, N // 4)):
    l = bytes(R.randrange(32, 127) for _ in range(R.randint(0, 40)))
    emit("gparse", [H(l)], "0", 0, "0")
for _ in range(N):
    emit("xvol", [R.choice([0, 1, 9, 10, 99, 100, 255, R.randrange(0, 70000), R.randrange(0, 2**32)])], ws=R.choice(["0", "1", "3", "5", "2:30", "4:60", "1:40", "0:200"]))
for op in ("xaf", "xsf"):
    for _ in range(N):
        emit(op, [any_khz()], ws=R.choice(["0", "1", "3", "7", "2:30", "4:60", "1:20", "0:200"]))

# ---- ATR833 ----
STX = 2
def frame(mid, payload, chk_xor=0, esc=True):
    body = bytes([ord('r'), mid])
    p = b"".join((bytes([b, b]) if (b == STX and esc) else bytes([b])) for b in payload)
    wire = body + p
    c = 0
    for b in wire: c ^= b
    return bytes([STX]) + wire + bytes([c ^ chk_xor])
def fbytes(khz):
    return bytes([khz // 1000, (khz % 1000) // 5])
def rfreq():
    r = R.random()
    if r < 0.6: return fbytes(valid_khz())
    if r < 0.75: return bytes([R.choice([118, 136, 137, 117, 0, 255, 2]), R.choice([0, 4, 5, 199, 200, 255, 2])])
    return bytes([R.randrange(256), R.randrange(256)])
def msg():
    k = R.random()
    if k < 0.18: return frame(0x13, rfreq())
    if k < 0.36: return frame(0x12, rfreq())
    if k < 0.44: return frame(0x11, b"")
    if k < 0.62: return frame(0x42, rfreq() + rfreq() + bytes(R.randrange(256) if R.random() < 0.8 else STX for _ in range(8)))
    if k < 0.64: return frame(0x06, bytes([R.randrange(256)]))
    if k < 0.67: return frame(0x06, bytes([R.randrange(256)]), chk_xor=STX)   # das Original rechnet bei ungerader Nutzlänge ein STX zu viel: nur so nimmt es ACK an
    if k < 0.72: return frame(0x15, bytes([R.randrange(256), R.randrange(256)]))
    if k < 0.78: return frame(0x10, b"")
    if k < 0.84: return frame(R.choice([0x13, 0x12, 0x42, 0x10, 0x11, 0x06, 0x15]), rfreq(), chk_xor=R.randrange(1, 256))   # falsche Prüfsumme
    if k < 0.88: return frame(R.choice([0x00, 0x01, 0x82, 0x43, 0xff]), bytes(R.randrange(256) for _ in range(R.randint(0, 5))))  # unbekannte Kennung
    if k < 0.92:  # falsche SYNC-Kennung
        f = bytearray(frame(0x13, rfreq())); f[1] = R.choice([0x00, 0x72 ^ 1, 0x02]); return bytes(f)
    if k < 0.95: return bytes([STX, STX, STX]) + frame(0x10, b"")  # mehrfaches STX
    if k < 0.98:  # fehlerhafte Verdopplung (STX im Nutzteil nur einfach)
        f = bytearray(frame(0x13, bytes([STX, 0x10]), esc=False)); return bytes(f)
    return bytes(R.randrange(256) for _ in range(R.randint(1, 12)))  # Müll

def chunks(data):
    r = R.random()
    if r < 0.3: return [data]
    if r < 0.5: return [data[i:i+1] for i in range(len(data))]
    cuts = sorted(R.sample(range(1, len(data)), min(len(data) - 1, R.randint(1, 4)))) if len(data) > 1 else []
    res, prev = [], 0
    for c in cuts + [len(data)]:
        res.append(data[prev:c]); prev = c
    return [x for x in res if x]

for _ in range(N):
    data = b"".join(msg() for _ in range(R.randint(1, 5)))
    if R.random() < 0.05: data = bytes(R.randrange(256) for _ in range(R.randint(250, 700))) + data  # größer als der 256-Byte-Puffer
    if R.random() < 0.05: data = bytes([STX, ord('r')] * R.randint(120, 200))  # unvollständige Köpfe füllen den Puffer
    if R.random() < 0.03: data = (bytes([STX, ord('r'), 0x42]) + bytes(R.randrange(256) for _ in range(300)))
    cl = [H(c) for c in chunks(data)]
    if R.random() < 0.15: cl.insert(R.randrange(len(cl) + 1), "-")   # leerer Aufruf: Original (Release) leert den Puffer
    emit("arx", [",".join(cl)], "0", 0)
for op in ("aaf", "asf"):
    for _ in range(N):
        emit(op, [any_khz()], ws=R.choice(["0", "1", "3", "7", "2:800", "4:1500", "1:700", "0:2500"]))
for _ in range(SEC_N):
    emit("aen", [], ws=R.choice(["0", "1", "3", "7", "2:800", "3:1100", "1:700", "0:2500"]))
for _ in range(SEC_N):
    emit("alink", [], ws=R.choice(["0", "0", "0:0:1", "0:0:2", "0:0:3"]))
for _ in range(max(10, SEC_N // 5)):
    emit("atick", [], ws=R.choice(["0", "0:0:1", "0:0:2", "0:0:3"]), cancel=0)
for _ in range(SEC_N // 2):
    emit("aen", [], ws=R.choice(["0:0:1", "0:0:2", "0:0:3"]))

# mut3 (atr833.rs:87, "s += 1" nach der Pruefsumme): gueltige Pruefsumme == STX, danach Rahmenrest ohne fuehrendes STX
R3 = random.Random(20261203)
for _ in range(max(20, N // 20)):
    # Pruefsumme muss gueltig sein: Nutzdaten suchen, deren XOR == STX ergibt
    while True:
        a = frame(R3.choice([0x13, 0x12]), fbytes(valid_khz()))
        if a[-1] == STX: break
    b = frame(R3.choice([0x12, 0x13, 0x10, 0x11]), fbytes(valid_khz()) if R3.random() < 0.7 else b"")[1:]
    cl = [H(a + b)] if R3.random() < 0.5 else [H(a), H(b)]
    emit("arx", [",".join(cl)], "0", 0)
random_order = out[:]
R.shuffle(random_order)
print("\n".join(random_order))
