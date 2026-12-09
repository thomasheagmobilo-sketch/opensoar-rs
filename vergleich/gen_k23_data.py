#!/usr/bin/env python3
# k23: Testeingaben fuer drv_k23_data (InfoBoxData: Data.cpp, Format.cpp, Units.cpp). Aufruf: gen_k23_data.py [anzahl] > eingaben.txt
# Zeile: 11 Einheiten, Vorbelegung (Titel Wert Kommentar als Hex, 3 Farben, Einheit, custom), Befehl, Argumente. Doubles = 16-stelliges Hex der Bits.
# Keine Perl-/Mac-Abhaengigkeit. Undefiniertes Verhalten wird nicht erzeugt: (int)-Umwandlungen nur im int-Bereich, nur gueltiges UTF-8,
# Zeichenketten aus Formatierern nie laenger als der 32-Byte-Puffer ohne Abschneiden-Pfad (nur Werte < 1e15).
import random, os, sys, struct
def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]
random.seed(int(os.environ.get("SEED", "23")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint
ch = random.choice
def hx(s):
    b = s.encode('utf-8')
    return b.hex() if b else '-'
SPECIAL = [0.0, -0.0, 0.5, -0.5, 1.5, 2.5, -1.5, 0.05, 0.15, 0.25, 0.35, 99.95, 99.5, 99.99, 100.0, 100.05, 999.5, 1000.0, 1e-9, 1e9, 123456789.5,
           1000.0, 100000.0, 185200.0, 160934.4, 99999.9, 3.6, 1.852, 0.3048, 27.77777777777778, 27.7, 55.5555, 15.0, 340.0, 1e14, -1e14, 5e-324, 0.1, 0.45]
NONFIN = [float('nan'), float('inf'), -float('inf')]   # -NaN nur fuer fmt-Ausgaben (printf druckt das Vorzeichen je nach libc verschieden: glibc "-nan", macOS/bionic "nan")
FMTNAN = -float('nan')
def val(allow_nonfinite=True, fmtnan=False):
    r = ri(0, 9)
    if allow_nonfinite and r == 0: return ch(NONFIN + ([FMTNAN] if fmtnan else []))
    if r < 3: return ch(SPECIAL)
    if r < 6: return random.uniform(-2000, 2000)
    if r < 8: return random.uniform(-1, 1) * 10 ** ri(-6, 12)
    return float(ri(-200000, 200000)) / ch([1, 2, 4, 8, 10, 100, 1000])
def nonan():
    while True:
        v = val()
        if v == v: return v
def ival(): return ch([0, 1, -1, 5, 9, 10, 59, 60, 99, 100, 999, 1000, 86399, 86400, -86400, 2**31 - 1, -2**31, 12345678, -7]) if ri(0, 2) else ri(-100000, 100000)
STR = ['', 'a', 'Test', 'Hoehe', 'Höhe', '€ uro', '12345678901234567890123456789012', '1234567890123456789012345678901',
       '123456789012345678901234567890ä', '12345678901234567890123456789ää', '1234567890123456789012345678€', '123456789012345678901234567€',
       '12345678901234567890123456789€', '1234567890123456789012345678901234567890', '123456789012345678901234567\U0001F600', '12345678901234567890123456\U0001F600xx',
       '« * »', '---', ' ', 'AB° CD']
def sx(): return hx(ch(STR))
def cfg():
    return [ri(1, 3), ri(9, 11), ri(12, 14), ri(4, 7), ri(4, 8), ri(4, 7), ri(4, 7), ri(15, 18), ri(19, 20), ri(21, 22), ri(0, 27)]
def deg():
    r = ri(0, 9)
    if r < 3: return ch([0.0, -0.0, 0.5, 1.0, -1.0, 1.4999, 1.5, 1.5001, -1.5, -1.4999, -1.5001, 179.5, 180.0, -180.0, 359.5, 359.4999, 360.0, 720.5, -0.5, 0.4999])
    if r < 7: return random.uniform(-720, 720)
    return random.uniform(-1, 1) * 10 ** ri(0, 8)
def hexdbl_user(): return h(val())
def pct():
    return h(ch([0.0, -0.0, 0.5, 0.99, -0.99, 99.9, 100.0, 100.5, 55.55, -1.5, 2147483000.0, -2147483000.0]) if ri(0, 1) else random.uniform(-300, 300))
ops = ['clear', 'invalid', 'valueinvalid', 'commentinvalid', 'custom', 'title', 'value', 'comment', 'colors', 'unit',
       'fv_f21', 'fv_f20', 'fv_f30', 'fv_f22', 'fv_int', 'fv_0202', 'fv_03', 'fv_slash', 'fc_02', 'fc_ft', 'fc_pts', 'ft_altn',
       'angle', 'beardiff', 'gr', 'cangle', 'cbeardiff', 'two', 'percent', 'cpercent', 'voltage',
       'dist', 'alt', 'arr', 'speed', 'tspeed', 'cdist', 'caltalt', 'cspeed', 'ctspeed', 'cvspeed']
out = []
def line(op, *args, c=None):
    c = c or cfg()
    pre = [sx(), sx(), sx(), ri(0, 5), ri(0, 5), ri(0, 5), ri(0, 28), ch([0, 1, 2**63, 2**64 - 1, ri(0, 10**6)])]
    out.append(' '.join(map(str, c + pre + [op] + list(args))))
for op in ops:                       # jeder Befehl mindestens einmal je Einheitenkonfiguration der ersten Zeilen
    for _ in range(6):
        i = len(out)
        if op == 'custom': line(op, ch([0, 1, 2**64 - 1, ri(0, 10**9)]))
        elif op in ('title', 'value', 'comment'): line(op, sx())
        elif op == 'colors': line(op, ri(0, 5))
        elif op == 'unit': line(op, ri(0, 28))
        elif op in ('fv_f21', 'fv_f20', 'fv_f30', 'fv_f22', 'fc_pts', 'voltage'): line(op, h(val(True, True)))
        elif op in ('fv_int', 'fv_03', 'fc_02', 'fc_ft'): line(op, ival())
        elif op == 'fv_0202': line(op, ival(), ival())
        elif op == 'fv_slash': line(op, ch([0, 1, 5, 99, 4294967295, ri(0, 5000)]), ch([0, 1, 5, 99, 4294967295, ri(0, 5000)]))
        elif op == 'ft_altn': line(op, ch([0, 1, 9, 4294967294, ri(0, 100)]))
        elif op in ('angle', 'cangle'): line(op, h(deg()), ch(['-', hx(' N'), hx('abcdefgh'), hx('°')]))
        elif op in ('beardiff', 'cbeardiff'): line(op, h(deg()))
        elif op == 'gr': line(op, h(val()))
        elif op == 'two': line(op, ch([0, 1, -1, 59, 60, 3599, 3600, 3661, 86399, 86400, -86399, -86400, 86401, 40000]) if ri(0, 1) else ri(-90000, 90000))
        elif op in ('percent', 'cpercent'): line(op, pct())
        elif op == 'cvspeed':
            sg = ri(0, 1); line(op, h(val(True) if not sg else nonan()), sg)   # "%+.0f" von NaN: glibc "+nan", macOS "nan"
        elif op in ('speed', 'tspeed', 'cspeed', 'ctspeed'): line(op, h(val()), ri(0, 1))
        elif op in ('dist', 'alt', 'arr', 'cdist', 'caltalt'): line(op, h(val()))
        else: line(op)
# Zufallsmischung bis N
while len(out) < N:
    op = ch(ops)
    i = len(out)
    # gleiche Wertebildung wie oben, per Wiederverwendung: ein Befehl, danach die letzte Zeile uebernehmen
    sub = []
    saved = out; out = sub
    # eine Runde des obigen Schemas fuer genau diesen Befehl
    if op == 'custom': line(op, ch([0, 1, 2**64 - 1, ri(0, 10**9)]))
    elif op in ('title', 'value', 'comment'): line(op, sx())
    elif op == 'colors': line(op, ri(0, 5))
    elif op == 'unit': line(op, ri(0, 28))
    elif op in ('fv_f21', 'fv_f20', 'fv_f30', 'fv_f22', 'fc_pts', 'voltage'): line(op, h(val(True, True)))
    elif op in ('fv_int', 'fv_03', 'fc_02', 'fc_ft'): line(op, ival())
    elif op == 'fv_0202': line(op, ival(), ival())
    elif op == 'fv_slash': line(op, ri(0, 5000), ri(0, 5000))
    elif op == 'ft_altn': line(op, ri(0, 100))
    elif op in ('angle', 'cangle'): line(op, h(deg()), ch(['-', hx(' N'), hx('abcdefgh')]))
    elif op in ('beardiff', 'cbeardiff'): line(op, h(deg()))
    elif op == 'gr': line(op, h(val()))
    elif op == 'two': line(op, ri(-100000, 100000))
    elif op in ('percent', 'cpercent'): line(op, pct())
    elif op == 'cvspeed':
        sg = ri(0, 1); line(op, h(val(True) if not sg else nonan()), sg)
    elif op in ('speed', 'tspeed', 'cspeed', 'ctspeed'): line(op, h(val()), ri(0, 1))
    elif op in ('dist', 'alt', 'arr', 'cdist', 'caltalt'): line(op, h(val()))
    else: line(op)
    out = saved; out.extend(sub)
print("\n".join(out[:max(N, 0)] if N >= len(ops) * 6 else out))
