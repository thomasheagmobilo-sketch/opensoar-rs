#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_devdrv5 (w8d: AR62xx). Zeilenformat: siehe drv_devdrv5.cpp.
# Argument N = Zeilen mit nur Empfang; Zeilen mit Senden (je Put 250 ms reale Wartezeit im Original): max(60, N/12).
import random, sys
R = random.Random(20261204)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
PUT_N = max(60, N // 12)
out = []

def H(b): return b.hex() if b else "-"

def crc16(data):
    crc = 0
    for b in data:
        crc ^= b << 8
        for _ in range(8):
            crc = ((crc << 1) ^ 0x8005) & 0xFFFF if crc & 0x8000 else (crc << 1) & 0xFFFF
    return crc

def frame(cmd, data, crc_mode="ok"):
    body = bytes([0xA5, 0x14, len(data) + 1, cmd]) + bytes(data)
    c = crc16(body)
    if crc_mode == "bad": c = (c + R.randrange(1, 65536)) & 0xFFFF
    if crc_mode == "zero": c = 0
    return body + bytes([c >> 8, c & 255])

def rnd(n): return bytes(R.randrange(256) for _ in range(n))

# bevorzugte Index-Werte (Gruppen von 16 + Feinindex), damit viele Frequenzen sinnvoll sind
def idx(): return R.choice([R.randrange(0, 65536), (R.randrange(0, 3041) & 0xFFF0) | R.randrange(16)])

POOL = [(idx(), idx()) for _ in range(5)]

def freq_frame(mode="ok"):
    a, p = R.choice(POOL) if R.random() < 0.5 else (idx(), idx())
    cmd = R.choice([22, 22, 22, 0x96])
    return frame(cmd, bytes([a >> 8, a & 255, p >> 8, p & 255]), mode)

def msg():
    k = R.random()
    if k < 0.30: return freq_frame()
    if k < 0.36: return freq_frame("bad")
    if k < 0.42: return freq_frame("zero")
    if k < 0.46: return frame(0, rnd(R.randrange(0, 6)))                    # Version
    if k < 0.52: return frame(R.choice([21, 1, 5, 0x7F, 0xFF, 23]), rnd(R.randrange(0, 8)))
    if k < 0.56: return frame(22, rnd(R.randrange(0, 8)))                    # falsche Datenlänge
    if k < 0.60: return bytes([0xA5, R.choice([0x14, 0x15, 0x00]), R.randrange(256)]) + rnd(R.randrange(0, 12))
    if k < 0.64: return frame(22, rnd(R.randrange(100, 140)))                # Länge > 122: nie vollständig
    if k < 0.68: return b"\xa5" + freq_frame()                              # A5 mitten im Rahmen
    if k < 0.72: return frame(22, bytes([0xA5, 0x14, 0, 0]))                # A5 in den Nutzdaten
    if k < 0.80:
        f = freq_frame(); return f + f                                   # gleicher Rahmen zweimal: Original ignoriert die zweite (gleiche CRC)
    return rnd(R.randrange(1, 8))

def chunks(data):
    r = R.random()
    if r < 0.4: return [data]
    n = R.randrange(1, 5) if r < 0.7 else R.randrange(1, 20)
    cuts = sorted(R.randrange(0, len(data) + 1) for _ in range(n - 1))
    parts, last = [], 0
    for c in cuts + [len(data)]:
        parts.append(data[last:c]); last = c
    return parts

def emit(args, ws=None, cancel=None, clk=None):
    if ws is None: ws = R.choice(["0", "0", "0", "1", "3", "5"])
    if cancel is None: cancel = R.choice([0, 0, 0, 0, 1, 2, 3])
    if clk is None: clk = R.choice(["0", "1.5", "12", "1000.7", "60000000"])
    out.append(" ".join(["aseq", str(ws), str(cancel), str(clk), args]))

def khz():
    r = R.random()
    if r < 0.30: return R.randrange(118000, 137000, 5)
    if r < 0.60: return R.randrange(118000, 137000)
    if r < 0.70: return R.choice([118000, 136995, 136999, 137000, 117999, 0, 5, 118003, 118007, 125020])
    return R.choice([R.randrange(0, 400000), 4294967295, 2200000000, 2147483647, 1275, 300000, 255000])

for _ in range(3):
    out.append("reg 0 0 0")
for _ in range(N):
    data = b"".join(msg() for _ in range(R.randrange(1, 6)))
    cl = [("rx:" + H(c)) for c in chunks(data)]
    emit(";".join(cl))
for _ in range(PUT_N):
    steps = []
    if R.random() < 0.6: steps.append("rx:" + H(freq_frame()))
    for _ in range(R.randrange(1, 5)):
        k = R.random()
        if k < 0.4: steps.append(R.choice(["af:", "sf:"]) + str(khz()))
        elif k < 0.55: steps.append(R.choice(["af:", "sf:"]) + str(R.randrange(118000, 137000, 5)))
        elif k < 0.8: steps.append("rx:" + H(freq_frame(R.choice(["ok", "ok", "ok", "bad", "zero"]))))
        else: steps.append("rx:" + H(rnd(R.randrange(1, 6))))
    ws = R.choice(["0", "0", "0", "1", "3", "0:0:1", "0:0:2", "1:100", "0:300", "5:60"])
    emit(";".join(steps), ws=ws, cancel=R.choice([0, 0, 0, 1, 2]))
# gezielte Paare: statischer CRC-Cache wirkt über Geräte hinweg (Zeile A setzt, Zeile B wiederholt denselben Rahmen)
for _ in range(max(10, PUT_N // 3)):
    f = H(freq_frame())
    emit("rx:" + f, ws="0")
    emit("rx:" + f + ";" + R.choice(["af:", "sf:"]) + str(khz()), ws="0")
# b_sending: erfolgreiche und gescheiterte Sendung, danach Empfang und weitere Sendung
for _ in range(max(10, PUT_N // 3)):
    ws = R.choice(["0", "0", "0:0:1", "0:0:2"])
    emit("af:" + str(khz()) + ";rx:" + H(freq_frame()) + ";sf:" + str(khz()) + ";af:" + str(khz()), ws=ws)
# mut3 (ar62xx.rs:174): Rahmen mit falschem zweiten Kopfbyte, aber gueltiger CRC - das Original verwirft ihn nach dem 2. Byte (rec_buf_len = 0).
# Sichtbar wird die Frequenz erst beim Senden (af/sf schreiben die gespeicherte Gegenfrequenz mit).
for _ in range(max(20, PUT_N // 4)):
    a, p = R.choice(POOL)
    d = bytes([a >> 8, a & 255, p >> 8, p & 255]); b = bytearray(frame(22, d)); b[1] = R.choice([0x15, 0x00, 0x13, 0xFF, 0xA5]); c = crc16(bytes(b[:-2])); b[-2:] = bytes([c >> 8, c & 255])
    emit("rx:" + H(bytes(b)) + ";" + R.choice(["af:", "sf:"]) + str(khz()), ws="0", cancel=0)
open("/dev/stdout", "w").write("\n".join(out) + "\n")
