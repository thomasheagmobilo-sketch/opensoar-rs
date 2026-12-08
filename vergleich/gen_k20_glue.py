#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k20_glue (ReadAirspace mit Textquellen, Welle k20).
# Aufruf: gen_k20_glue.py [anzahl] > eingaben.txt ; Zeilen: "glue <Runden> {<QNH hex> <Q1> <Q2> <Q3>}*"
# Quelle: N fehlt, ! unlesbar, - leerer Text, sonst Hex. Dateigeneratoren aus gen_k2c_luftraum.py.
import os, sys, random
_here = os.path.dirname(os.path.abspath(__file__))
_src = open(os.path.join(_here, "gen_k2c_luftraum.py")).read()
_src = _src[:_src.index("lines = []")]
_n = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
g = {}
exec(compile(_src.replace('os.environ.get("SEED", "21")', 'os.environ.get("SEED", "20")'), "gen_k2c_luftraum.py", "exec"), g)
random = g["random"]; ri = g["ri"]; ch = g["ch"]; rr = g["rr"]; hd = g["hd"]; tx = g["tx"]
make_file = g["make_file"]; encode = g["encode"]; open_air = g["open_air"]; tnp = g["tnp"]
circle_block = g["circle_block"]; poly_block = g["poly_block"]

def good_file():
    L = []
    for _ in range(ri(1, 3)):
        L += ch([circle_block, poly_block])()
    return encode(L)

def cut(b):
    return b[:ri(0, len(b))] if b else b

def src(prev):
    r = rr()
    if r < .09: return "N"
    if r < .16: return "!"
    if r < .23: return "-"
    if prev and r < .36: return ch(prev)            # gleiche Datei nochmal: doppelte Lufträume
    if r < .50: return tx(good_file())
    if r < .58: return tx(good_file() + make_file())   # gut, dann kaputt/anderer Typ
    if r < .64: return tx(cut(good_file()))            # abgeschnitten
    if r < .68: return tx(b"\xef\xbb\xbf" + good_file())
    if r < .72: return tx(good_file().replace(b"\r\n", b"\n").replace(b"\n", ch([b"\r", b"\r\n", b"\n\n"])))
    if r < .75: return tx(bytes(ri(0, 255) for _ in range(ri(1, 60))))   # Muell
    return tx(make_file())

PRESS = [1013.25, 1013.25, 1013.25, 1000.0, 980.5, 1030.7, 950.0, 0.0, 1.0, 1100.0, 1e6, -5.0, 1013.0, 1013.9, 500.25]

def line():
    rounds = 1 if rr() < .8 else ri(2, 3)
    t = ["glue", str(rounds)]
    prev = []
    for _ in range(rounds):
        t.append(hd(ch(PRESS)))
        ss = [src(prev) for _ in range(3)]
        if rr() < .2: ss = [ss[2], ss[0], ss[1]]          # vertauschte Reihenfolge
        if rr() < .1: ss[1] = ss[0] if ss[0] not in "N!" else ss[1]
        prev = [s for s in ss if s not in ("N", "!", "-")]
        t += ss
    return " ".join(t)

print("\n".join(line() for _ in range(_n)))
