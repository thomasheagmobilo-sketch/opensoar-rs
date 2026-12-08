#!/usr/bin/env python3
# Testeingaben fuer drv_k21_linie (Device/Util/LineSplitter.cpp). Aufruf: gen_k21_linie.py N
# Haeppchen von 1-2 Bytes, abgeschnittenes UTF-8, Ende ohne Zeilenumbruch, \r\n/\r/\n gemischt, Tabs/Steuerzeichen/NUL, Zeilen von 250 bis 600 Byte
# (Pufferueberlauf bei 256), Zeilen mit 'X' am Anfang (Abbruch des Empfangs), neuer Zerleger zwischendurch.
import random, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
r = random.Random(21022)
def hx(b): return b.hex() if b else "-"
def textline():
    k = r.random()
    if k < 0.15: body = b""
    elif k < 0.25: body = bytes(r.randrange(0, 256) for _ in range(r.randrange(1, 40)))      # Binaermuell inkl. NUL
    elif k < 0.35: body = ("$GPGGA,12ä€\U0001F600" * r.randrange(1, 4)).encode()   # UTF-8 (wird je nach Schnitt zerlegt)
    elif k < 0.40: body = b"X" + bytes(r.randrange(32, 127) for _ in range(r.randrange(0, 20)))
    elif k < 0.55: body = bytes(r.randrange(32, 127) for _ in range(r.choice([250, 254, 255, 256, 257, 300, 511, 512, 600])))
    elif k < 0.65: body = b"abc \t \x01\x02 \x1f"                                              # Steuerzeichen und Leerraum am Ende
    elif k < 0.75: body = b"\x00abc"
    else: body = bytes(r.randrange(32, 127) for _ in range(r.randrange(1, 60)))
    return body
def stream():
    out = b""
    for _ in range(r.randrange(1, 8)):
        out += textline() + r.choice([b"\n", b"\r\n", b"\r\n", b"\n", b"\r", b"\r\r\n", b"\n\n", b""])
    if r.random() < 0.3: out = out[:-1] if out else out
    return out
def chunks(b):
    i = 0; res = []
    mode = r.random()
    while i < len(b):
        if mode < 0.35: k = r.choice([1, 2])
        elif mode < 0.6: k = r.randrange(1, 12)
        elif mode < 0.8: k = r.randrange(1, 300)
        else: k = len(b)
        res.append(b[i:i + k]); i += k
    return res
lines = ["n", "d " + hx(b"abc"), "d " + hx(b"\n"), "d " + hx(b"def\r\n"), "d " + hx(bytes(range(32, 127)) * 3), "d " + hx(b"X1\nabc\n"), "d " + hx("é".encode()[:1]), "d " + hx("é".encode()[1:] + b"\n"), "n", "d " + hx(b"a" * 256), "d -", "d " + hx(b"a" * 255), "d -", "d " + hx(b"b\n"), "n", "d " + hx(b"c" * 256 + b"\n")]
while len(lines) < N:
    if r.random() < 0.08: lines.append("n")
    for c in chunks(stream()):
        lines.append("d " + hx(c))
for l in lines[:N]: print(l)
