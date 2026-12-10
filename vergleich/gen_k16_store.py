#!/usr/bin/env python3
# Testeingaben fuer drv_k16_store (Task/TaskStore.cpp): Datenordner mit .tsk/.cup/.igc (Gross-/Kleinschreibung der Endung, Unterordner,
# Punkt-Dateien, fremde Endungen, kaputte Dateien, lange Namen). Zeile: store <extra> <n> {<relpfad-hex> <daten-hex>}*
# Aufgabennamen sind je Aufruf verschieden (Gleichstand wuerde std::sort im Original instabil ordnen).
import sys
from k2d_gen import *
sys.argv = [sys.argv[0]] + sys.argv[1:]
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
_gsave = {"__file__": __file__.replace("gen_k16_store.py", "gen_k16_save.py")}
_s = open(__file__.replace("gen_k16_store.py", "gen_k16_save.py"), encoding="utf-8").read()
exec(_s[:_s.index("def lines():")].replace("N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000", ""), _gsave)   # sdoc, wdoc
_c = open(__file__.replace("gen_k16_store.py", "gen_k2d_cup.py"), encoding="utf-8").read()
_gcup = {"__file__": __file__}
exec(_c[:_c.index("def lines_out():")].replace("N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000", ""), _gcup)
_i = open(__file__.replace("gen_k16_store.py", "gen_k2d_igc.py"), encoding="utf-8").read()
_gigc = {"__file__": __file__}
exec(_i[:_i.index("def lines():")].replace("N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000", ""), _gigc)
BASES = ["Alpha", "beta", "Gamma", "delta", "Zeta", "münchen", "Ärger", "Eis", "x y", "Z", "AA", "a-b", "a_b", "Tag1", "tag10", "tag2", "Ost", "West", "Nord", "Süd", "ßeta", "Eta"]
def cup_data():
    return _gcup["to_bytes"](_gcup["doc"]())
def mk(ci):
    k = ri(0, 11)
    if k <= 3: return ch([".tsk", ".TSK", ".Tsk", ".tSk"]), _gsave["sdoc"]()
    if k == 4: return ".tsk", _gsave["wdoc"]()
    if k == 5: return ch([".cup", ".CUP"]), cup_data()
    if k == 6: return ch([".igc", ".IGC"]), _gigc["doc"]()[0]
    if k == 7: return ch([".txt", ".tsk.bak", ".tsx", "", ".xctsk", ".gpx"]), b"x"
    if k == 8: return ".tsk", ch([b"", b"garbage", b"<Task/>", b"<Other/>"])
    return ".tsk", _gsave["sdoc"]()
def lines():
    n = ch([0, 1, 1, 2, 3, 4, 5, 7])
    used = set(); fs = []
    for i in range(n):
        while True:
            b = ch(BASES) + ("%d" % ri(0, 99) if rr() < 0.6 else "")
            if rr() < 0.08: b = "x" * ri(236, 243) + "%d" % ri(0, 9999)
            ext, data = mk(i)
            name = b + ext
            if name.lower() not in used and b.lower() not in used: break
        used.add(name.lower()); used.add(b.lower())
        pre = ""
        r = rr()
        if r < 0.2: pre = "sub/"
        elif r < 0.3: pre = "sub/deep/"
        elif r < 0.37: pre = ".hid/"
        if rr() < 0.08: name = "." + name
        fs.append((pre + name).encode("utf-8") if True else b"")
        fs[-1] = (fs[-1], data)
    # Namen unterschiedlich halten: gleiche Dateinamen in verschiedenen Ordnern vermeiden (siehe oben: je Name einmal)
    return ["store %d %d %s" % (ri(0, 1), len(fs), " ".join("%s %s" % (tx(a), tx(b)) for a, b in fs))]
# w29: .cup, deren Aufgabenliste eine Ausnahme ausloest (erst gueltiges UTF-8, dann ungueltiges Byte)
_w29 = [b'-----Related Tasks-----\n"\xc3\xa9",a\n"\xff",b\n']
def lines_w29():
    if _w29:
        return ["store 1 1 %s %s" % (tx(b"kaputt.cup"), tx(_w29.pop()))]
    return lines()
run(lines_w29, N)
