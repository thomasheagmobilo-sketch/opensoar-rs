#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k22_text (util/EscapeBackslash.cpp, system/SystemLoad.cpp). Aufruf: gen_k22_text.py [anzahl]
#   esc TEXT           UnescapeBackslash (Hex, "-" = leer)
#   load INHALT|M|D    SystemLoadCPU: Dateiinhalt (Hex), M = Datei fehlt, D = Verzeichnis statt Datei
# Erzwungen: Endbackslash, leer, bereits escaped (\\n), \r \n \\ \x, NUL im Text, Texte an der 2045-Grenze (2043..2048 Zeichen,
# Paar genau auf der Grenze), sehr lang; load: 1 Kern ("cpu  ..." + "cpu0 ..."), viele Kerne, Zusatzspalten, zu wenig Zahlen,
# Vorzeichen, Leerraum, Dezimalpunkt, Text statt Zahl, Zaehler die sinken/stehen bleiben, 255 und Werte ueber 255 Prozent
# (Abschneiden auf 8 Bit), Ruecksetzen der Verlaufstabelle mit 5x Nullzeile, Datei laenger als 255 Byte (read-Grenze).
import random, os, sys
random.seed(int(os.environ.get("SEED", "22")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint
ch = random.choice

def tx(b):
    if isinstance(b, str):
        b = b.encode('latin-1', 'replace')
    return bytes(b).hex() if b else "-"

def esc_text():
    r = ri(0, 12)
    if r == 0: return b""
    if r == 1: return b"abc\\"
    if r == 2: return b"\\n"
    if r == 3: return b"\\\\n"            # bereits escaped: \\n -> \n (Backslash + n)
    if r == 4: return b"a\\r\\n\\\\b\\t\\x\\"
    if r == 5: return b"a\x00b\\n"
    if r == 6:
        n = ri(2040, 2050); base = bytearray(b"a" * n)
        p = ri(2038, 2048)
        if p + 2 <= n: base[p:p+2] = b"\\n"
        return bytes(base)
    if r == 7:
        return b"x" * ri(2043, 2048) + b"\\\\" + b"y" * ri(0, 4)
    if r == 8: return bytes(ri(1, 255) for _ in range(ri(1, 3000)))
    if r == 9: return b"\\" * ri(1, 12)
    if r == 10: return (b"\\n" * ri(1000, 1100)) + b"q"
    n = ri(0, 40)
    return bytes(ch(b"ab\\\\\\rnrt \n\r\x01\xe4") for _ in range(n))

def num():
    r = ri(0, 9)
    if r < 6: return ri(0, 10**6)
    if r == 6: return ri(0, 2**40)
    if r == 7: return 0
    return ri(0, 2**50)

class Cpu:
    def __init__(self): self.reset()
    def reset(self): self.u = num(); self.n = num() % 1000; self.s = num(); self.i = max(1, num())

def stat_text(c, mode):
    if mode == 0:   # normale Zeile, Zusatzspalten, dann Kernzeilen
        extra = " ".join(str(ri(0, 1000)) for _ in range(ri(0, 6)))
        t = "cpu  %d %d %d %d %s\n" % (c.u, c.n, c.s, c.i, extra)
        for k in range(ri(0, 8)):
            t += "cpu%d %d %d %d %d 0 0 0 0 0 0\n" % (k, c.u // 4, c.n // 4, c.s // 4, c.i // 4)
        t += "intr 12345 0 0\nctxt 99\n"
        return t
    if mode == 1: return "cpu  %d %d %d %d\n" % (c.u, c.n, c.s, c.i)
    if mode == 2: return "cpu %d %d %d %d\n" % (c.u, c.n, c.s, c.i)            # nur ein Leerzeichen
    if mode == 3: return "cpu0 %d %d %d %d\n" % (c.u, c.n, c.s, c.i)           # verrutscht: user=0
    if mode == 4: return "cpu  %d %d %d\n" % (c.u, c.n, c.s)                   # eine Zahl fehlt
    if mode == 5: return "cpu  %d %d %d x%d\n" % (c.u, c.n, c.s, c.i)          # Text statt Zahl
    if mode == 6: return "cpu\t%d\t%d\n%d   %d\n" % (c.u, c.n, c.s, c.i)       # Tabulator/Zeilenumbruch als Leerraum
    if mode == 7: return "cpu  +%d -%d %d %d\n" % (c.u, c.n % 7, c.s, c.i)    # Vorzeichen
    if mode == 8: return "cpu  %d.5 %d %d %d\n" % (c.u, c.n, c.s, c.i)         # Dezimalpunkt
    if mode == 9: return "intr 1 2 3 4\n"
    if mode == 10: return ""
    if mode == 11: return "cpu  %d %d %d %d\n" % (c.u, c.n, c.s, c.i) + "x" * ri(250, 400)   # Datei ueber 255 Byte
    if mode == 12: return ("cpu  %d %d %d" % (c.u, c.n, c.s)).ljust(ri(250, 258), " ") + " %d\n" % c.i  # vierte Zahl an der read-Grenze (255 Zeichen)
    if mode == 16: return "cpu  %d %d %d %d\n" % (ri(10**19, 10**30), c.n, c.s, ri(10**19, 10**25))   # Zahlen ueber i64
    if mode == 13: return "CPU  %d %d %d %d\n" % (c.u, c.n, c.s, c.i)         # Grossschreibung
    if mode == 14: return "cpu  %d %d %d %d\n" % (c.u, c.n, c.s, c.i)
    return "cpu  0 0 0 0\n"

def load_seq(out):
    c = Cpu()
    r = ri(0, 5)
    if r == 0:       # Verlaufstabelle leeren (5 Nullzeilen, idle 0 => kein Wert)
        for _ in range(5): out.append("load " + tx("cpu  0 0 0 0\n"))
    k = ri(2, 12)
    for _ in range(k):
        m = ri(0, 30)
        if m == 15: out.append("load M"); continue
        if m == 16: out.append("load D"); continue
        d = ri(0, 6)
        if d == 0: pass                                        # Zaehler stehen
        elif d == 1: c.i += ri(0, 100); c.u += ri(0, 100)      # normaler Fortschritt
        elif d == 2: c.u += ri(0, 10**5); c.i += ri(0, 10**5); c.s += ri(0, 1000)
        elif d == 3: c.u = max(0, c.u - ri(0, 10**4))          # busy sinkt: negatives Ergebnis
        elif d == 4: c.i = max(1, c.i - ri(0, 5))              # idle sinkt
        elif d == 5: c.u += ri(0, 2**20); c.i = max(1, c.i - ri(0, 2**20))   # Anteil ueber 100 Prozent / 255
        else: c.reset()
        mode = ch([0, 1, 1, 1, 14, 14, 14, 14, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 12, 13, 16, 16]) if ri(0, 3) == 0 else ch([0, 1, 14])
        out.append("load " + tx(stat_text(c, mode)))

def load_255(out):
    # Vergleich gegen die Zeile von vor 5 Aufrufen (Verlaufstabelle): erst 5 Basiszeilen, dann die Zielzeile.
    # Modus 0: genau 255 Prozent (Wert 255 gilt als ungueltig: busy-Anstieg 2,55..2,56 mal Gesamtanstieg, idle sinkt); Modus 1: Gesamtanstieg 0
    c = Cpu(); c.i = 10**6; c.n = 0
    if ri(0, 1) == 0:
        T = ri(1, 1000); B = -(-255 * T // 100)
        while 100 * B // T != 255: T = ri(1, 1000); B = -(-255 * T // 100)
    else:
        B = ri(1, 1000); T = 0
    for _ in range(5): out.append("load " + tx("cpu  %d 0 %d %d\n" % (c.u, c.s, c.i)))
    out.append("load " + tx("cpu  %d 0 %d %d\n" % (c.u + B, c.s, c.i + T - B)))
    out.append("load " + tx("cpu  %d 0 %d %d\n" % (c.u + B, c.s, c.i + T - B + ri(1, 9))))

out = []
while len(out) < N:
    if ri(0, 60) == 0:
        load_255(out)
    elif ri(0, 8) < 7:
        out.append("esc " + tx(esc_text()))
    else:
        load_seq(out)
print("\n".join(out[:N]))
