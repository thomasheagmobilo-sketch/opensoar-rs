#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_devdrv6 (w8d: Anemoi). Zeile: nrx 0 0 <clk> <hex,hex,...>
# Die CRC-Tabelle wurde mechanisch aus Anemoi.cpp übernommen (nur zum Erzeugen gültiger Prüfbytes).
import random, struct, sys
R = random.Random(20261205)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
TABLE = [0, 7, 14, 9, 28, 27, 18, 21, 56, 63, 54, 49, 36, 35, 42, 45, 112, 119, 126, 121, 108, 107, 98, 101, 72, 79, 70, 65, 84, 83, 90, 93, 224, 231, 238, 233, 252, 251, 242, 245, 216, 223, 214, 209, 196, 195, 202, 205, 144, 151, 158, 153, 140, 139, 130, 133, 168, 175, 166, 161, 180, 179, 186, 189, 199, 192, 201, 206, 219, 220, 213, 210, 255, 248, 241, 246, 227, 228, 237, 234, 183, 176, 185, 190, 171, 172, 165, 162, 143, 136, 129, 134, 147, 148, 157, 154, 39, 32, 41, 46, 59, 60, 53, 50, 31, 24, 17, 22, 3, 4, 13, 10, 87, 80, 89, 94, 75, 76, 69, 66, 111, 104, 97, 102, 115, 116, 125, 122, 137, 142, 135, 128, 149, 146, 155, 156, 177, 182, 191, 184, 173, 170, 163, 164, 249, 254, 247, 240, 229, 226, 235, 236, 193, 198, 207, 200, 221, 218, 211, 212, 105, 110, 103, 96, 117, 114, 123, 124, 81, 86, 95, 88, 77, 74, 67, 68, 25, 30, 23, 16, 5, 2, 11, 12, 33, 38, 47, 40, 61, 58, 51, 52, 78, 73, 64, 71, 82, 85, 92, 91, 118, 113, 120, 127, 106, 109, 100, 99, 62, 57, 48, 55, 34, 37, 44, 43, 6, 1, 8, 15, 26, 29, 20, 19, 174, 169, 160, 167, 178, 181, 188, 187, 150, 145, 152, 159, 138, 141, 132, 131, 222, 217, 208, 215, 194, 197, 204, 203, 230, 225, 232, 239, 250, 253, 244, 243]
def crc(b):
    v = 0
    for x in b: v = TABLE[v ^ x]
    return v
def seal(body, mode="ok"):
    c = crc(body)
    last = c ^ TABLE.index(0)   # T[c ^ last] = 0
    if mode == "bad": last ^= R.randrange(1, 256)
    return bytes(body) + bytes([last])
LEN = {"S": 3, "w": 9, "W": 9, "a": 10, "A": 10, "d": 12, "D": 12, "M": 4}
def i16(v): return struct.pack(">h", max(-32768, min(32767, v)))
def i8(v): return struct.pack("b", v)
def pick(*cands):
    r = R.random()
    if r < 0.6: return R.choice(cands)
    if r < 0.8: return R.randrange(-300, 600)
    return R.randrange(-32768, 32768)
def b8(*cands):
    if R.random() < 0.6: return R.choice(cands)
    return R.randrange(-128, 128)
def rb(n): return bytes(R.randrange(256) for _ in range(n))
def sentence(code=None, mode="ok"):
    code = code or R.choice("aAwWdDSM")
    if code in "aA":
        p = i16(pick(-181, -180, 0, 180, 181, 90)) + i8(b8(-91, -90, 0, 90, 91)) + i16(pick(-1, 0, 360, 361, 180)) + i16(pick(0, 1000, 1001)) + rb(4)
    elif code in "wW":
        p = i16(pick(-1, 0, 360, 361, 90)) + bytes([R.choice([0, 100, 200, 201, 255, R.randrange(256)])]) + i16(pick(-1, 0, 360, 361, 270)) + bytes([R.choice([0, 7, 200, 201, 255, R.randrange(256)])]) + i16(pick(-1, 0, 360, 361)) + rb(1)
    elif code in "dD":
        p = i16(pick(-1, 0, 499, 500, 120)) + i16(pick(-1, 0, 499, 500, 150)) + i16(pick(-1, 0, 499, 500, 270)) + i16(pick(-1, 0, 360, 361)) + i8(b8(-51, -50, 0, 100, 101)) + rb(1) + i16(pick(-1, 0, 300, 301, 100))
    else:
        p = b""
    need = LEN[code] + 4 - 3
    p = (p + rb(need))[:need]
    return seal(b"$" + code.encode() + p, mode)
def stream():
    k = R.random()
    if k < 0.45: return sentence()
    if k < 0.55: return sentence(mode="bad")
    if k < 0.62: return b"$" + bytes([R.choice(b"xZ0\x00\xff$")]) + rb(R.randrange(0, 4))
    if k < 0.70: return rb(R.randrange(1, 6))
    if k < 0.76: return b"$"
    if k < 0.82: return sentence()[:R.randrange(1, 6)]
    return sentence(R.choice("aAwWdD"))
def chunks(data):
    r = R.random()
    if r < 0.35: return [data]
    n = R.randrange(2, 5) if r < 0.65 else R.randrange(2, 30)
    cuts = sorted(R.randrange(0, len(data) + 1) for _ in range(n - 1))
    parts, last = [], 0
    for c in cuts + [len(data)]:
        parts.append(data[last:c]); last = c
    return [p for p in parts if p]
H = lambda b: b.hex()
out = ["reg 0 0 0"] * 3
clks = ["0", "1.5", "12", "1000.7", "60000000"]
for _ in range(N):
    data = b"".join(stream() for _ in range(R.randrange(1, 7))) or b"$"
    out.append("nrx 0 0 %s %s" % (R.choice(clks), ",".join(H(c) for c in chunks(data))))
# Puffergrenzen: Rahmenfolge mit unvollständigem Rest bei/um 256 Bytes, danach weitere Chunks
for _ in range(max(60, N // 6)):
    target = R.choice([240, 245, 250, 252, 254, 255, 256, 257, 300, 512])
    data = b""
    while len(data) < target - 18:
        data += sentence(R.choice("aAwWdDSM"))
    part = sentence(R.choice("aAwWdD"))[:R.randrange(1, 12)]
    first = (data + part + rb(max(0, target - len(data) - len(part))))[:target] if R.random() < 0.3 else data + part
    ch = [first]
    for _ in range(R.randrange(1, 4)):
        ch.append(sentence() if R.random() < 0.5 else rb(R.randrange(1, 40)))
    out.append("nrx 0 0 %s %s" % (R.choice(clks), ",".join(H(c) for c in ch)))
print("\n".join(out))
