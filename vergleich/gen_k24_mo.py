#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k24_mo (Language/MOFile + Table, Welle k24).
# Aufruf: gen_k24_mo.py [anzahl] > eingaben.txt
# Zeilen: "mo <Hex|-> {<Suchtext hex|->}*", "big <n> <flip>", "table".
# Erzwungen: beide Byte-Reihenfolgen und ungueltige Magic, Tabellen genau am Ende / eins davor / eins dahinter,
# n = 0 / Tabellenplatz genau / +1, Eintrags-Offsets und -Laengen auf der Grenze (size-1, size, size+1),
# fehlendes Abschluss-NUL, eingebettetes NUL, Dateikopf 27/28/29 Byte, n-Grenze 0xFFFFF/0x100000 (big).
# Nur Linux/Android/Mac (Little Endian, unsigned 32 Bit): die Byte-Reihenfolge-Weiche wird mit beiden Magics erzwungen.
import os, sys, random, struct
random.seed(int(os.environ.get("SEED", "24")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint
rr = random.random
ch = random.choice

POOL = [b"", b"a", b"b", b"ab", b"Hello", b"hello", b"Zeit", b"Zeit\xc3\xa4", b"\xff\xfe", b"\x80", b"x" * 40,
        b"Menu|Open", b"%d items", b"\xc3\xa4\xc3\xb6\xc3\xbc", b"a b", b"A"]

def hx(b):
    return b.hex() if b else "-"

def pk(fmt_end, *v):
    return struct.pack(fmt_end + "I" * len(v), *v)

class Mo:
    """Baut eine .mo-Datei; alle Kopfwerte und Eintraege sind nachtraeglich aenderbar."""
    def __init__(self, pairs, end="<"):
        self.end = end
        self.pairs = pairs
        n = len(pairs)
        gap1 = ch([0, 0, 0, 4, 8])
        self.orig_off = 28 + gap1
        gap2 = ch([0, 0, 4])
        self.tr_off = self.orig_off + 8 * n + gap2
        pool_off = self.tr_off + 8 * n + ch([0, 0, 3])
        self.body = bytearray()
        self.pool_off = pool_off
        self.ent = []   # (orig_len, orig_off, tr_len, tr_off)
        pos = pool_off
        pool = bytearray()
        o_ent = []; t_ent = []
        for o, t in pairs:
            o_ent.append([len(o), pos]); pool += o + b"\0"; pos += len(o) + 1
        for o, t in pairs:
            t_ent.append([len(t), pos]); pool += t + b"\0"; pos += len(t) + 1
        self.o_ent = o_ent; self.t_ent = t_ent; self.pool = bytes(pool)
        self.magic = 0x950412de
        self.rev = ch([0, 0, 1])
        self.n = n
        self.hash_size = ch([0, 0, 5])
        self.hash_off = ch([0, pool_off + len(pool)])
        self.cut = None

    def build(self):
        e = self.end
        head = pk(e, self.magic, self.rev, self.n, self.orig_off, self.tr_off, self.hash_size, self.hash_off)
        buf = bytearray(self.tr_off + 8 * len(self.t_ent) + 64)
        buf[0:28] = head
        for i, (l, o) in enumerate(self.o_ent):
            buf[self.orig_off + 8 * i: self.orig_off + 8 * i + 8] = pk(e, l, o) if self.orig_off + 8 * i + 8 <= len(buf) else b""
        for i, (l, o) in enumerate(self.t_ent):
            buf[self.tr_off + 8 * i: self.tr_off + 8 * i + 8] = pk(e, l, o) if self.tr_off + 8 * i + 8 <= len(buf) else b""
        # Pool hinter die Tabellen (auch bei ueberlappenden Tabellen: Pool zuletzt)
        end_tab = max(self.orig_off + 8 * len(self.o_ent), self.tr_off + 8 * len(self.t_ent))
        data = bytes(buf[:end_tab])
        if len(data) < self.pool_off:
            data += bytes(self.pool_off - len(data))
        data = data[:self.pool_off] + self.pool
        if self.cut is not None:
            data = data[:self.cut]
        return data

def good(n=None):
    n = ri(0, 6) if n is None else n
    return [(ch(POOL), ch(POOL)) for _ in range(n)]

def swap32(x):
    return struct.unpack("<I", struct.pack(">I", x & 0xffffffff))[0]

def make():
    r = rr()
    end = ch(["<", "<", ">"])
    m = Mo(good(), end)
    n = len(m.pairs)
    size = len(m.build())
    mode = ri(0, 19)
    if mode == 0:
        pass
    elif mode == 1:
        m.magic = ch([0x950412df, 0x12de9504, 0, 0xffffffff, 0xde120494, 0x950412dd, swap32(0x950412de) ^ 1])
    elif mode == 2:   # Tabellenanfang genau an den Grenzen
        which = ch(["o", "t", "ot"])
        d = ch([0, 1, -1, 2, -7, 8, 9])
        if "o" in which: m.orig_off = size - 8 * n + d
        if "t" in which: m.tr_off = size - 8 * n + d
    elif mode == 3:   # n an den Grenzen
        m.n = ch([0, n + 1, max(n - 1, 0), 0xfffff, 0x100000, 0x100001, 0xffffffff, 0x7fffffff, 0x1000000])
    elif mode == 4:   # Tabellenanfang hinter dem Ende
        d = ch([0, 1, 2, 8])
        m.orig_off = ch([size, size + d, 0xffffffff, 0x80000000, size - 1])
        if rr() < .5: m.tr_off = ch([size, size + d, 0xffffffff, size - 8 * n])
    elif mode == 5 and n > 0:   # Eintrag der Originale: Offset an den Grenzen
        i = ri(0, n - 1)
        m.o_ent[i][1] = ch([size - 1, size, size + 1, size - 2, 0, 27, 28, 0xffffffff])
    elif mode == 6 and n > 0:   # Eintrag der Uebersetzungen: Offset an den Grenzen
        i = ri(0, n - 1)
        m.t_ent[i][1] = ch([size - 1, size, size + 1, size - 2, 0, 28, 0xffffffff])
    elif mode == 7 and n > 0:   # Laenge an den Grenzen
        i = ri(0, n - 1); lst = ch([m.o_ent, m.t_ent])
        l = lst[i][0]
        lst[i][0] = ch([l + 1, max(l - 1, 0), size - 1, size, size + 1, 0xffffffff, 0, l + 2])
    elif mode == 8 and n > 0:   # offset+length genau am Ende: letztes Byte ist NUL
        i = ri(0, n - 1); lst = ch([m.o_ent, m.t_ent])
        lst[i][0] = ch([0, 1, 2]); lst[i][1] = size - lst[i][0] - ch([1, 1, 0, 2])
    elif mode == 9:   # Dateikopf zu kurz / genau
        m.cut = ch([0, 1, 4, 27, 28, 29, 35, 36])
    elif mode == 10:  # abgeschnitten
        m.cut = ri(0, size)
    elif mode == 11 and n > 0:   # eingebettetes NUL im Text
        pairs = list(m.pairs); i = ri(0, n - 1)
        o, t = pairs[i]
        pairs[i] = (o + b"\0x", t) if rr() < .5 else (o, b"\0" + t)
        m2 = Mo(pairs, end); m2.o_ent = [list(x) for x in m2.o_ent]
        m = m2
        # Laengen wie in der Datei: voller Text mit NUL
    elif mode == 12 and n > 0:   # Abschluss-NUL fehlt: Laenge um 1 groesser als der Text, folgt ein Nicht-NUL
        i = ri(0, n - 1); lst = ch([m.o_ent, m.t_ent]); lst[i][0] += 1
    elif mode == 13:  # Hash-Felder irgendwas
        m.hash_size = ri(0, 0xffffffff); m.hash_off = ri(0, 0xffffffff); m.rev = ri(0, 0xffffffff)
    elif mode == 14 and n > 1:   # doppelte Originale: erster Treffer gilt
        pairs = list(m.pairs); pairs[1] = (pairs[0][0], pairs[1][1]); m = Mo(pairs, end)
    elif mode == 15:   # Tabellen ueberlappen / tauschen
        m.tr_off = m.orig_off
    elif mode == 16 and n > 0:  # Eintrag zeigt in die Tabelle (Text aus Binaerdaten): Laenge 0 an Tabellenstelle
        i = ri(0, n - 1); m.o_ent[i][0] = 0; m.o_ent[i][1] = m.orig_off + ri(0, 8 * n)
    elif mode == 17:
        m.n = 0
    elif mode == 18 and n > 0:  # Uebersetzung mit Fehler, Originale ok (zweite Schleife)
        i = ri(0, n - 1); m.t_ent[i][1] = size + ch([0, 1, 5])
    data = m.build()
    return data, m

def queries(m):
    q = []
    for o, t in m.pairs:
        if rr() < .7: q.append(o)
        if rr() < .15: q.append(t)
    q += [ch(POOL) for _ in range(ri(0, 3))]
    if rr() < .3: q.append(b"")
    if rr() < .2 and m.pairs:
        o = ch(m.pairs)[0]; q.append(o + b"x"); q.append(o[:-1] if o else b"?"); q.append(o + b"\0zz"); q.append(b"\0" + o)
    q = q[:ri(1, 8)] if q else [b"a"]
    return q

lines = ["table"]
for n in (0, 1, 1, 0xfffff, 0xfffff, 0x100000, 0x100000):
    pass
# selbstbezuegliche Kleinstdatei: n=1, beide Tabellen bei Byte 8 (Eintrag = die Kopfwoerter n und Tabellenoffset: Laenge 1, Offset 8);
# Dateigroesse 26..30 prueft die Kopfgroesse 28 (Kopf kuerzer als 28 Byte ist Fehler, ab 28 gilt die Datei)
for flip in (0, 1):
    for size in range(26, 31):
        e = ">" if flip else "<"
        h = struct.pack("<I", 0x950412de) if not flip else struct.pack("<I", 0xde120495)
        h += struct.pack(e + "IIIIII", 0, 1, 8, 8, 0, 0)
        h = (h + bytes(64))[:size]
        lines.append("mo " + hx(h) + " 01 -")
lines += ["big 0 0", "big 1 0", "big 1 1", "big 1048575 0", "big 1048575 1", "big 1048576 0", "big 1048576 1", "big 1048577 0"]
while len(lines) < N:
    data, m = make()
    lines.append("mo " + hx(data) + " " + " ".join(hx(x) for x in queries(m)))
print("\n".join(lines))
