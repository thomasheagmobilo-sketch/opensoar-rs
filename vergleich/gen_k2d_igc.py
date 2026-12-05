#!/usr/bin/env python3
# Testeingaben fuer drv_k2d_igc (TaskFileIGC, C-Records). Aufruf: gen_k2d_igc.py [anzahl]
import sys
from k2d_gen import *
from k2d_gegen import gegen
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def dms_lat(v):
    s = "N" if v >= 0 else "S"; v = abs(v)
    d = int(v); m = (v - d) * 60
    mm = int(m); th = int(round((m - mm) * 1000))
    if th >= 1000: th = 999
    return "%02d%02d%03d%s" % (d, mm, th, s)
def dms_lon(v):
    s = "E" if v >= 0 else "W"; v = abs(v)
    d = int(v); m = (v - d) * 60
    mm = int(m); th = int(round((m - mm) * 1000))
    if th >= 1000: th = 999
    return "%03d%02d%03d%s" % (d, mm, th, s)
def loc():
    k = ri(0, 9)
    if k == 0:   # Extremwerte, Minuten-Tausendstel 0/59999
        la = ch(["0000000N", "0000000S", "9000000N", "9000000S", "8959999N", "4559999S", "0059999N"])
        lo = ch(["00000000E", "00000000W", "18000000E", "18000000W", "17959999E", "17959999W", "00059999E"])
        return la + lo
    if k == 1:   # Minuten-Tausendstel genau an der Grenze 60000 und Gradgrenzen
        la = ch(["0060000N", "0060000S", "9100000N", "8960000N", "0059999N", "4500001N"])
        lo = ch(["00060000E", "00060000W", "18100000E", "17960000E", "00059999E", "04500001E"])
        return (la + dms_lon(rr() * 360 - 180)) if rr() < 0.4 else ((dms_lat(rr() * 180 - 90) + lo) if rr() < 0.5 else la + lo)
    return dms_lat(rr() * 180 - 90) + dms_lon(rr() * 360 - 180)
def name():
    k = ri(0, 6)
    if k == 0: return ""
    if k == 1: return "Start"
    if k == 2: return ch(["Task", "Zeit U", "A B", "x" * ri(1, 200), "Z\xfcrich", "\x80\xff", "A\x01B"])
    return "".join(ch("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 -_") for _ in range(ri(1, 20)))
def header(n, tname=None, date=None):
    d = date or "%02d%02d%02d" % (ri(1, 28), ri(1, 12), ri(0, 99))
    t = "%02d%02d%02d" % (ri(0, 23), ri(0, 59), ri(0, 59))
    fd = ch([d, "000000", "999999", "%02d%02d%02d" % (ri(1, 28), ri(1, 12), ri(0, 99))])
    tid = ch(["0001", "ABCD", "    ", "0000"])
    return "C" + d + t + fd + tid + ("%02d" % n) + (tname if tname is not None else name())
def tp(n=None):
    return "C" + loc() + name()
def doc():
    k = ri(0, 14)
    nt = ri(0, 4)
    parts = []
    if k == 0:
        return b"", "empty"
    if k == 1:   # nur Kopf
        parts.append(header(nt))
    elif k == 2:   # Anzahl passt (Start + nt + Ziel)
        parts.append(header(nt)); parts += [tp() for _ in range(nt + 2)]
    elif k == 3:   # mit Abflug-/Landepunkt
        parts.append(header(nt)); parts += [tp() for _ in range(nt + 4)]
    elif k == 4:   # Anzahl passt nicht
        parts.append(header(nt)); parts += [tp() for _ in range(ri(0, 8))]
    elif k == 5:   # viele Punkte
        n = ri(5, 30); parts.append(header(n)); parts += [tp() for _ in range(n + 2)]
    elif k == 6:   # Nicht-C-Zeilen dazwischen
        parts.append("HFDTE010199"); parts.append(header(nt)); parts.append("B1101355206343N00006198WA0058700558")
        parts += [tp() for _ in range(nt + 2)]; parts.append("LXXXtext")
    elif k == 7:   # kurze / zu lange Zeilen
        parts.append(header(nt, ""))
        for _ in range(nt + 2):
            l = tp()
            parts.append(l[:ri(0, len(l))] if rr() < 0.4 else l)
    elif k == 8:   # kaputter Kopf
        h = header(nt)
        h = ch([h[:ri(1, 24)], "C", "Cxx", h[:13] + "ZZZZZZ" + h[19:], h[:23] + "xx" + h[25:], h[:23] + "AB"])
        parts.append(h); parts += [tp() for _ in range(nt + 2)]
    elif k == 9:   # zweiter Kopf: wird als Wegpunkt gelesen
        parts.append(header(nt)); parts.append(header(1)); parts += [tp() for _ in range(nt + 1)]
    elif k == 10:  # Kopf mit 99 / 100 Punkten
        n = ch([99, 0, 1]); parts.append(header(n)); parts += [tp() for _ in range(min(n + 2, 6))]
    elif k == 11:  # ungueltige Koordinaten
        parts.append(header(nt))
        for _ in range(nt + 2):
            l = "C" + ch(["9100000N", "0000060N", "0060000N", "00000X0N", "0000000X"]) + ch(["00000000E", "18100000E", "00060000E", "000000AAE"]) + name()
            parts.append(l if rr() < 0.5 else tp())
    elif k == 12:  # Leerzeichen/Name mit Mehrbyte
        parts.append(header(nt, "Mein Task")); parts += [tp() for _ in range(nt + 2)]
    else:
        parts.append(header(nt)); parts += [tp() for _ in range(nt + 2)]
    e = eol()
    eolsep = e if rr() < 0.8 else ch([b"\n", b"\r\n"])
    data = b""
    for p in parts:
        data += p.encode("latin-1") + (eolsep if rr() < 0.9 else ch([b"\n", b"\r\n"]))
    if rr() < 0.15 and data.endswith((b"\n",)):
        data = data.rstrip(b"\r\n")
    return data, ""
def nulein(data):
    # NUL-Byte an Zeilenanfang + 0..6 einfuegen (C-Code sieht die Zeile bis zum NUL)
    ps = [i + 1 for i, c in enumerate(data) if c == 10] + [0]
    p = min(len(data), ch(ps) + ri(0, 6))
    return data[:p] + b"\x00" + data[p:]
def lines():
    data, _ = doc()
    if rr() < 0.1: data = nulein(data)
    ext = ch([".igc", ".IGC", ".Igc", ".igc"])
    r = [get(ext, data), lst(ext, data)]
    if rr() < 0.05: r.append(lst(ch([".igcx", "igc", ".xyz", ""]), data))
    if rr() < 0.05: r.append(get(ch([".igcx", "igc", ".ig", ".xyz", ""]), data))
    return r
for _l in gegen("igc"): print(_l)   # dauerhafte Gegeneingaben des Widerlegers (zusaetzlich zu N)
run(lines, N)
