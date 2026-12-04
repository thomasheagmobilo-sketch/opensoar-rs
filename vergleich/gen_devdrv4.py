#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_devdrv4 (w8d: KRT2). Zeilenformat: siehe drv_devdrv4.cpp.
# Argument N = Fälle JE Hauptfunktion (Nebenfunktionen N/4, mindestens 100).
import random, sys
R = random.Random(20261203)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
SEC_N = max(100, N // 4)
out = []
STX, ACK, NAK = 2, 6, 0x15

def H(b):
    return b.hex() if b else "-"

def emit(op, args, ws=None, cancel=None, clk=None):
    if ws is None: ws = R.choice(["0", "0", "0", "1", "3", "5", "0:100", "0:300", "1:100"])
    if cancel is None: cancel = R.choice([0, 0, 0, 0, 1, 2, 3])
    if clk is None: clk = R.choice(["0", "1.5", "12", "12", "1000.7", "60000000"])
    out.append(" ".join([op, str(ws), str(cancel), str(clk)] + [str(a) for a in args]))

def name8():
    k = R.random()
    if k < 0.4: return bytes(R.choice(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ 0123456789.-") for _ in range(8))
    if k < 0.6: return bytes(R.randrange(0, 256) for _ in range(8))
    if k < 0.7: return b"abc\x00defg"
    return bytes(R.randrange(0x20, 0x7f) for _ in range(8))

def freq_frame(cmd, good=True):
    mhz, khz = R.randrange(256), R.randrange(256)
    if R.random() < 0.5: mhz, khz = R.randrange(118, 137), R.randrange(0, 200)
    c = mhz ^ khz
    if not good: c = (c + R.randrange(1, 256)) & 255
    return bytes([STX, cmd, mhz, khz]) + name8() + bytes([c])

CMDS = b"8BDEFJKLMOVWYo" + b"m"

def msg():
    k = R.random()
    if k < 0.18: return freq_frame(ord('U'))
    if k < 0.36: return freq_frame(ord('R'))
    if k < 0.42: return freq_frame(R.choice([ord('U'), ord('R')]), good=False)
    if k < 0.47: return bytes([STX, ord('Z')]) + bytes(R.randrange(256) for _ in range(11)) + bytes([R.choice([0x53, 0x53, ACK, NAK, STX, R.randrange(256)])])   # letztes Byte: bei falscher Laenge sichtbar als RCQ-Antwort
    if k < 0.52: return bytes([STX, ord('A')]) + bytes(R.randrange(256) for _ in range(3)) + bytes([R.choice([0x53, 0x53, ACK, NAK, STX, R.randrange(256)])])
    if k < 0.58: return bytes([STX, ord('C')])
    if k < 0.70: return bytes([STX, R.choice(CMDS)])
    if k < 0.74: return bytes([STX, R.randrange(256)])
    if k < 0.80: return b"S"
    if k < 0.86: return bytes([ACK])
    if k < 0.90: return bytes([NAK])
    if k < 0.94: return bytes([STX])
    return bytes(R.randrange(256) for _ in range(R.randrange(1, 6)))

def chunks(data):
    r = R.random()
    if r < 0.4: return [data]
    if r < 0.7: n = R.randrange(1, 5)
    else: n = R.randrange(1, 14)
    cuts = sorted(R.randrange(0, len(data) + 1) for _ in range(n - 1))
    parts, last = [], 0
    for c in cuts + [len(data)]:
        parts.append(data[last:c]); last = c
    return parts

for _ in range(3):
    emit("reg", [], ws="0", cancel=0, clk="0")
for _ in range(N):
    data = b"".join(msg() for _ in range(R.randrange(1, 8)))
    if R.random() < 0.06: data = data + bytes(R.randrange(256) for _ in range(R.randrange(250, 700)))
    cl = [H(c) for c in chunks(data)]
    if R.random() < 0.15: cl.insert(R.randrange(len(cl) + 1), "-")
    emit("krx", [",".join(cl)])

def khz_any():
    r = R.random()
    if r < 0.5: return R.randrange(118000, 137000, 5)
    return R.choice([0, 5, 117995, 137000, 100000, 118003, 255000, 255995, 256000, 300000, 1275, 999995, R.randrange(0, 400000)])

def nm():
    k = R.random()
    if k < 0.1: return "N"
    if k < 0.2: return "-"
    if k < 0.5: return H(bytes(R.choice(b"ABCDEFGH ijklmn012-") for _ in range(R.randrange(1, 12))))
    if k < 0.65: return H(bytes(R.randrange(256) for _ in range(R.randrange(1, 14))))
    if k < 0.75: return H(b"ab\x00cd")
    return H(bytes(R.randrange(0x20, 0x7f) for _ in range(R.randrange(1, 20))))

def rchunk():
    k = R.random()
    if k < 0.45: return "06"
    if k < 0.55: return "15"
    if k < 0.60: return "0615"
    if k < 0.65: return "1506"
    if k < 0.70: return H(freq_frame(ord('U')) + bytes([ACK]))
    if k < 0.75: return H(bytes([STX, ord('C'), ACK]))
    if k < 0.80: return H(bytes([0x41, 0x42]))      # Müll ohne Antwort
    return "-"

def replies():
    k = R.random()
    if k < 0.45: return "06"
    if k < 0.60: return "15,06"
    if k < 0.65: return "15,15,06"
    if k < 0.70: return "15,15,15"          # schnell: NAK beendet die Wartezeit sofort
    if k < 0.72: return "-"                 # 3 x 250 ms reale Wartezeit im Original
    if k < 0.74: return "15,-,06"
    return ",".join(rchunk() for _ in range(R.randrange(1, 14)))

for _ in range(N):
    emit(R.choice(["kaf", "ksf"]), [khz_any(), nm(), replies()])
open("/dev/stdout", "w").write("\n".join(out) + "\n")
