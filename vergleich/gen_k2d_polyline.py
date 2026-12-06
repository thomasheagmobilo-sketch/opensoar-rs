#!/usr/bin/env python3
# Testeingaben fuer drv_k2d_polyline. Aufruf: gen_k2d_polyline.py [anzahl]
import random, sys, os
random.seed(int(os.environ.get("SEED", "21")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint; ch = random.choice
def tx(b):
    return bytes(b).hex() if b else "-"
def enc(v):
    # Google-Polyline-Kodierung eines vorzeichenbehafteten Werts
    v = (v << 1) ^ (v >> 63) if v >= 0 else ~(v << 1)
    out = bytearray()
    while v >= 0x20:
        out.append(((v & 0x1f) | 0x20) + 63); v >>= 5
    out.append(v + 63)
    return bytes(out)
def coord(lim):
    k = ri(0, 9)
    if k == 0: return ch([0, 1, -1, lim, -lim, lim + 1, -lim - 1, 2**31 - 1, -2**31, 2**33, -2**33])
    if k == 1: return ri(-lim * 2, lim * 2)
    return ri(-lim, lim)
def pt(order=0):
    return enc(coord(18000000)) + enc(coord(9000000))
def valid_pt():
    return enc(ri(-17999999, 17999999)) + enc(ri(-8999999, 8999999))
def mutate(b):
    b = bytearray(b)
    for _ in range(ri(1, 2)):
        k = ri(0, 4); i = ri(0, max(0, len(b) - 1))
        if k == 0 and b: del b[i]
        elif k == 1 and b: b[i] = ri(0, 255)
        elif k == 2: b[i:i] = bytes([ch([62, 63, 126, 127, 128, 255, 0, 32])])
        elif k == 3: b = b[:i]
        else: b[i:i] = bytes([ri(63, 126)])
    return bytes(b)
def line():
    cmd = ch(["int", "geo", "lonlat", "decode", "decode"])
    k = ri(0, 11)
    if k == 0: d = b""
    elif k == 1: d = bytes([ri(0, 255)])
    elif k == 2: d = bytes(ri(63, 126) for _ in range(ri(1, 12)))
    elif k == 3: d = bytes([ri(95, 126)] * ri(5, 9)) + bytes([ri(63, 94)])   # lange Folgen: Shift >= 32
    elif k == 4: d = enc(coord(2**20)) + enc(coord(2**20))
    elif k <= 7: d = pt()
    elif k == 8: d = b"".join(pt() for _ in range(ri(1, 4)))
    elif k == 9: d = b"".join(valid_pt() for _ in range(ri(1, 6)))
    elif k == 10: d = mutate(b"".join(valid_pt() for _ in range(ri(1, 4))))
    else: d = enc(ri(-2**34, 2**34)) + enc(ri(-2**34, 2**34))
    if ri(0, 6) == 0 and d: d = d[:ri(0, len(d))]
    if ri(0, 8) == 0: d = d + bytes([ri(63, 126) for _ in range(ri(1, 2))])
    return cmd + " " + tx(d)
# Pflichtfaelle
fixed = ["int -", "decode -", "int " + tx(enc(0)), "int " + tx(enc(-1)), "geo " + tx(valid_pt()), "lonlat " + tx(valid_pt()),
         "decode " + tx(valid_pt() + valid_pt()), "decode " + tx(enc(9000000) + enc(0)), "decode " + tx(enc(9000001) + enc(0)),
         "decode " + tx(enc(0) + enc(18000001)), "decode " + tx(enc(0) + enc(18000000)), "decode " + tx(enc(-9000000) + enc(-18000000)),
         "int " + tx(bytes([0x7f] * 7 + [0x3f])), "int " + tx(bytes([126] * 6 + [63])), "int " + tx(bytes([126] * 7 + [63])),
         "int " + tx(bytes([62])), "int " + tx(bytes([127])), "int " + tx(bytes([0x80 + 70])), "int " + tx(bytes([126])), "geo " + tx(enc(1)), "lonlat " + tx(enc(1))]
lines = list(fixed)
while len(lines) < N: lines.append(line())
print("\n".join(lines[:max(N, len(fixed))]))
